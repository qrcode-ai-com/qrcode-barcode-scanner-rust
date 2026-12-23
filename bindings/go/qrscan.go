// SPDX-License-Identifier: MIT

// Package qrscan reads QR codes and barcodes from an image file through the installed qrscan
// command of the QR Code & Barcode Scanner engine.
//
// The package holds no decoder. It starts the command, which you install separately, and
// returns its JSON report unchanged. One scan is one process. The command is started from a
// list of arguments, with no shell: a file name is never interpreted, whatever it holds. The
// package uses the standard library only, with no cgo.
//
//	scanner := qrscan.New("") // qrscan on PATH
//	report, err := scanner.Scan(ctx, "label.png", qrscan.Fast, qrscan.ProfileBudget)
//	for _, detection := range report.Detections {
//		fmt.Printf("%s %q\n", detection.Symbology, detection.Text)
//	}
package qrscan

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"os/exec"
	"regexp"
	"strconv"
	"strings"
	"sync"
)

// SupportedEngine is the oldest engine line this package accepts. It accepts that line and every
// later release of the same major version: within a major version the engine adds keys to its
// report and never renames or removes one, so a newer qrscan needs no newer package. A report
// that lacks a key this package reads is refused all the same.
const SupportedEngine = "0.13"

// Profile says how much work one scan does. The values are the ones `qrscan --profile` takes.
type Profile string

const (
	// Full decodes and judges how well a QR code scans.
	Full Profile = "full"
	// Fast decodes first, with a reduced judgment.
	Fast Profile = "fast"
	// Frame decodes only: the report carries no score.
	Frame Profile = "frame"
)

// A time budget for the engine, in milliseconds.
const (
	// ProfileBudget keeps the profile's own budget.
	ProfileBudget = -1
	// Unbounded sets no budget: the result then does not depend on how busy the machine is.
	Unbounded = 0
)

// ErrBinaryNotFound means the qrscan command could not be started: it is not installed, not on
// PATH or not executable.
var ErrBinaryNotFound = errors.New("qrscan: the qrscan command could not be started")

// UnsupportedVersionError means the installed qrscan is not one this package accepts: older than
// SupportedEngine, of another major version, or a command that does not say its version.
type UnsupportedVersionError struct {
	// Version is what the command reported, empty when it reported none.
	Version string
}

func (e *UnsupportedVersionError) Error() string {
	major, _, _ := strings.Cut(SupportedEngine, ".")
	install := fmt.Sprintf("install qrscan %s.0 or a later %s.x release", SupportedEngine, major)
	switch _, older := accepts(e.Version); {
	case e.Version == "":
		return "qrscan: the installed qrscan does not say its version: " + install
	case older:
		return fmt.Sprintf("qrscan: the installed qrscan is version %s, too old for this package: %s", e.Version, install)
	default:
		return fmt.Sprintf("qrscan: the installed qrscan is version %s, which this package does not know: update the package, or %s", e.Version, install)
	}
}

var engineRelease = regexp.MustCompile(`^(\d{1,9})\.(\d{1,9})\.\d+(?:[-+].*)?$`)

// accepts says whether this package reads the reports of an engine version, and whether that
// version is older than the ones it reads.
func accepts(version string) (accepted, older bool) {
	installed, oldest := engineRelease.FindStringSubmatch(version), engineRelease.FindStringSubmatch(SupportedEngine+".0")
	if installed == nil {
		return false, false
	}
	// The pattern leaves digits only, few enough for an int.
	major, _ := strconv.Atoi(installed[1])
	minor, _ := strconv.Atoi(installed[2])
	oldestMajor, _ := strconv.Atoi(oldest[1])
	oldestMinor, _ := strconv.Atoi(oldest[2])
	if major != oldestMajor {
		return false, major < oldestMajor
	}
	return minor >= oldestMinor, minor < oldestMinor
}

// ScanError means the engine refused the file or the options, or its output could not be read.
type ScanError struct {
	// ExitCode is the command's exit code.
	ExitCode int
	// EngineCode is the engine's own code, such as QRS-001 for a file that is not an image.
	// It is empty when the message carries none.
	EngineCode string
	// Message is one line of the command's own message.
	Message string
}

func (e *ScanError) Error() string { return "qrscan: the scan failed: " + e.Message }

// Detection is one decoded content. The full entry, with its payload and measured places, is
// in Report.JSON.
type Detection struct {
	// Symbology is the kind of code, such as qr_code or code128.
	Symbology string
	// Text is the decoded text. Treat it as untrusted data: a QR code can hold any text.
	Text string
	// Raw is the exact bytes of the content, for content that is not text.
	Raw []byte
}

// Score is the scannability judgment of a QR code.
type Score struct {
	// Value is the composite score, from 0 to 100.
	Value int
}

// Report is one scan report. JSON is the text the engine printed, unchanged: nothing is
// renamed, rounded or recalculated. The other fields only read it. A report with no detection
// is a valid result, not an error.
type Report struct {
	// JSON is the engine's report, exactly as printed.
	JSON []byte
	// ExitCode is 0 when qrscan found a code and 1 when it found none.
	ExitCode int
	// Detections holds one entry per distinct content.
	Detections []Detection
	// Score is nil when the engine made no judgment: the frame profile, or a budget that ran
	// out. Nil is never zero.
	Score *Score
	// Complete is false when the time budget cut the scan: an empty report then proves nothing.
	Complete bool
	// EngineVersion is the engine that wrote the report, such as 0.11.0.
	EngineVersion string
}

// Found reports whether at least one code was decoded.
func (r *Report) Found() bool { return len(r.Detections) > 0 }

// Scanner starts one qrscan command. It is safe for concurrent use.
type Scanner struct {
	binary string
	// What `qrscan --capabilities` answered, kept once the command has answered.
	mu           sync.Mutex
	probed       bool
	capabilities []byte
	version      string
	failure      error
}

// New returns a Scanner for the given command: a name looked up on PATH or a path. An empty
// name means "qrscan".
func New(binary string) *Scanner {
	if binary == "" {
		binary = "qrscan"
	}
	return &Scanner{binary: binary}
}

// Scan reads the codes of one image file (PNG, JPEG, WebP or GIF). budgetMs is ProfileBudget,
// Unbounded or a number of milliseconds. Cancelling ctx stops the command.
func (s *Scanner) Scan(ctx context.Context, imagePath string, profile Profile, budgetMs int) (*Report, error) {
	if imagePath == "" || strings.ContainsRune(imagePath, 0) {
		return nil, errors.New("qrscan: the image path must be a file path")
	}
	if profile != Full && profile != Fast && profile != Frame {
		return nil, fmt.Errorf("qrscan: unknown profile %q", profile)
	}
	if budgetMs < ProfileBudget {
		return nil, errors.New("qrscan: the budget is ProfileBudget, Unbounded or a number of milliseconds")
	}
	_, version, err := s.probe(ctx)
	if err != nil {
		return nil, err
	}
	arguments := []string{"--profile", string(profile)}
	if budgetMs != ProfileBudget {
		arguments = append(arguments, "--budget-ms", strconv.Itoa(budgetMs))
	}
	// After "--" the command reads a file name, even one that starts with a dash.
	arguments = append(arguments, "--", imagePath)
	exit, stdout, stderr, err := s.run(ctx, arguments)
	if err != nil {
		return nil, err
	}
	if exit != 0 && exit != 1 {
		return nil, refusal(exit, stderr)
	}
	report, err := read(stdout)
	if err != nil {
		return nil, &ScanError{ExitCode: exit, Message: fmt.Sprintf(
			"the report of qrscan %s cannot be read (%v): update the package, or install qrscan %s.0", version, err, SupportedEngine)}
	}
	report.ExitCode = exit
	return report, nil
}

// read gives the fields of a printed report. Every key it reads must be there: a report that
// lacks one is an error, never a code with an empty text or a scan that looks complete.
func read(printed []byte) (*Report, error) {
	var decoded struct {
		Detections []struct {
			Symbology *string `json:"symbology"`
			Content   *struct {
				Text *string `json:"text"`
				Raw  *[]byte `json:"raw"`
			} `json:"content"`
		} `json:"detections"`
		Score *struct {
			Value *int `json:"value"`
		} `json:"score"`
		Trace struct {
			BudgetExhausted *bool `json:"budget_exhausted"`
		} `json:"trace"`
		Versions struct {
			Scanner string `json:"scanner"`
		} `json:"versions"`
	}
	if err := json.Unmarshal(printed, &decoded); err != nil {
		return nil, err
	}
	// A null score is a scan without a judgment. Only the keys tell it from a missing one.
	var keys map[string]json.RawMessage
	if err := json.Unmarshal(printed, &keys); err != nil {
		return nil, err
	}
	_, scored := keys["score"]
	switch {
	case decoded.Detections == nil:
		return nil, errors.New("no detections")
	case !scored:
		return nil, errors.New("no score")
	case decoded.Score != nil && decoded.Score.Value == nil:
		return nil, errors.New("no score.value")
	case decoded.Trace.BudgetExhausted == nil:
		return nil, errors.New("no trace.budget_exhausted")
	case decoded.Versions.Scanner == "":
		return nil, errors.New("no versions.scanner")
	}
	report := &Report{JSON: printed, Complete: !*decoded.Trace.BudgetExhausted, EngineVersion: decoded.Versions.Scanner}
	for index, row := range decoded.Detections {
		missing := ""
		switch {
		case row.Symbology == nil:
			missing = "symbology"
		case row.Content == nil:
			missing = "content"
		case row.Content.Text == nil:
			missing = "content.text"
		case row.Content.Raw == nil:
			missing = "content.raw"
		}
		if missing != "" {
			return nil, fmt.Errorf("no detections[%d].%s", index, missing)
		}
		report.Detections = append(report.Detections, Detection{Symbology: *row.Symbology, Text: *row.Content.Text, Raw: *row.Content.Raw})
	}
	if decoded.Score != nil {
		report.Score = &Score{Value: *decoded.Score.Value}
	}
	return report, nil
}

// Capabilities returns what the installed command can read, as the JSON it printed: its
// versions, decode engines and symbologies.
func (s *Scanner) Capabilities(ctx context.Context) ([]byte, error) {
	capabilities, _, err := s.probe(ctx)
	return capabilities, err
}

// EngineVersion returns the version of the installed engine, such as 0.11.0. It fails with
// UnsupportedVersionError when this package does not accept that version.
func (s *Scanner) EngineVersion(ctx context.Context) (string, error) {
	_, version, err := s.probe(ctx)
	return version, err
}

// probe asks the command what it is and keeps the answer. A command that could not run, or a
// call that was cancelled, is not remembered: the next call asks again.
func (s *Scanner) probe(ctx context.Context) ([]byte, string, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.probed {
		return s.capabilities, s.version, s.failure
	}
	exit, stdout, _, err := s.run(ctx, []string{"--capabilities"})
	if err != nil {
		return nil, "", err
	}
	var decoded struct {
		Versions struct {
			Scanner string `json:"scanner"`
		} `json:"versions"`
	}
	s.probed = true
	if exit != 0 || json.Unmarshal(stdout, &decoded) != nil {
		s.failure = &UnsupportedVersionError{}
		return nil, "", s.failure
	}
	s.capabilities, s.version = stdout, decoded.Versions.Scanner
	if accepted, _ := accepts(s.version); !accepted {
		s.failure = &UnsupportedVersionError{Version: s.version}
	}
	return s.capabilities, s.version, s.failure
}

// run starts the command with these arguments and waits for it. The error is nil when the
// command ran, whatever its exit code.
func (s *Scanner) run(ctx context.Context, arguments []string) (exit int, stdout, stderr []byte, err error) {
	// A list, not a string: the program is started directly, with no shell in between.
	command := exec.CommandContext(ctx, s.binary, arguments...)
	var out, errOut bytes.Buffer
	command.Stdout, command.Stderr = &out, &errOut
	err = command.Run()
	if ctx.Err() != nil {
		return 0, nil, nil, fmt.Errorf("qrscan: the command was stopped: %w", ctx.Err())
	}
	var exited *exec.ExitError
	switch {
	case err == nil:
		return 0, out.Bytes(), errOut.Bytes(), nil
	case errors.As(err, &exited):
		return exited.ExitCode(), out.Bytes(), errOut.Bytes(), nil
	default:
		return 0, nil, nil, fmt.Errorf("%w (%s): %v", ErrBinaryNotFound, s.binary, err)
	}
}

var engineCode = regexp.MustCompile(`\[(QRS-\d{3})\]`)

func refusal(exit int, stderr []byte) *ScanError {
	failure := &ScanError{ExitCode: exit}
	if match := engineCode.FindSubmatch(stderr); match != nil {
		failure.EngineCode = string(match[1])
	}
	line, _, _ := strings.Cut(strings.TrimSpace(string(stderr)), "\n")
	line = strings.TrimSpace(strings.TrimPrefix(strings.TrimSpace(line), "✖"))
	line = strings.Map(func(r rune) rune {
		if r < 0x20 || r == 0x7f {
			return ' '
		}
		return r
	}, line)
	if len(line) > 300 {
		line = line[:300]
	}
	failure.Message = line
	return failure
}
