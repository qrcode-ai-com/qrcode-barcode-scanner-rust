// SPDX-License-Identifier: MIT

// The examples pkg.go.dev shows. The ones without an Output line need the qrscan command and
// an image: the comments give what they print with label.png, the test label of the README.
// Decoded text is printed with %q: a stranger wrote it, and it can hold terminal control
// sequences.

package qrscan_test

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"log"
	"time"

	qrscan "github.com/qrcode-ai-com/qrcode-barcode-scanner-go"
)

// Read every code of one image.
func Example() {
	scanner := qrscan.New("") // finds qrscan on PATH

	report, err := scanner.Scan(context.Background(), "label.png", qrscan.Fast, qrscan.Unbounded)
	if err != nil {
		log.Fatal(err)
	}
	for _, code := range report.Detections {
		fmt.Printf("%s %q\n", code.Symbology, code.Text)
	}
	// Prints, for the test label:
	// qr_code "https://qrc-ai.com/76xMa"
	// code128 "STOCK-4827"
}

// Stop the command when it takes too long, as in an HTTP handler that holds a request. The
// context is then the only limit, so a report that comes back is always finished.
func ExampleScanner_Scan() {
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()

	report, err := qrscan.New("").Scan(ctx, "label.png", qrscan.Frame, qrscan.Unbounded)
	if errors.Is(err, context.DeadlineExceeded) {
		fmt.Println("too slow: the command was stopped")
		return
	}
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(len(report.Detections), "codes")
	// Prints, for the test label:
	// 2 codes
}

// An image without a code is a result, not an error. Complete tells a finished search from one
// that the time limit cut.
func ExampleReport_Found() {
	report, err := qrscan.New("").Scan(context.Background(), "coffee.jpg", qrscan.Fast, qrscan.Unbounded)
	if err != nil {
		log.Fatal(err)
	}
	switch {
	case report.Found():
		fmt.Println("at least one code")
	case report.Complete:
		fmt.Println("no code in this image")
	default:
		fmt.Println("the time limit stopped the search: scan again with qrscan.Unbounded")
	}
	// Prints, for a picture of a cup of coffee:
	// no code in this image
}

// Read the place of each code from the engine's own report.
func ExampleReport() {
	report, err := qrscan.New("").Scan(context.Background(), "label.png", qrscan.Fast, qrscan.Unbounded)
	if err != nil {
		log.Fatal(err)
	}
	var full struct {
		Detections []struct {
			Symbology   string
			Occurrences []struct {
				Geometry struct {
					Kind   string
					Points []struct{ X, Y float64 }
				}
			}
		}
	}
	if err := json.Unmarshal(report.JSON, &full); err != nil {
		log.Fatal(err)
	}
	for _, code := range full.Detections {
		for _, copy := range code.Occurrences {
			fmt.Println(code.Symbology, copy.Geometry.Kind, len(copy.Geometry.Points), "points")
		}
	}
	// Prints, for the test label:
	// qr_code quad 4 points
	// code128 segment 2 points
}

// Tell a file that is not an image from every other failure.
func ExampleScanError() {
	_, err := qrscan.New("").Scan(context.Background(), "notes.txt", qrscan.Fast, qrscan.ProfileBudget)

	var refused *qrscan.ScanError
	if errors.As(err, &refused) && refused.EngineCode == "QRS-001" {
		fmt.Println("not a PNG, JPEG, WebP or GIF image")
	}
	// Prints, for a text file:
	// not a PNG, JPEG, WebP or GIF image
}

// Say how to install the command when it is missing.
func ExampleNew() {
	scanner := qrscan.New("/no/such/folder/qrscan")

	_, err := scanner.Scan(context.Background(), "label.png", qrscan.Fast, qrscan.ProfileBudget)
	if errors.Is(err, qrscan.ErrBinaryNotFound) {
		fmt.Println("install qrscan first: brew install qrcode-ai-com/tap/qrscan")
	}
	// Output: install qrscan first: brew install qrcode-ai-com/tap/qrscan
}
