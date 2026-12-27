# frozen_string_literal: true

# SPDX-License-Identifier: MIT
#
# The gem of the QR Code & Barcode Scanner engine. It is built only from the tree that
# scripts/ruby-gem.py stage writes, never from this folder: that tree holds the version file, the
# Ruby that uniffi-bindgen generated and the one native library of its platform. Each gem is a
# platform gem; there is no generic gem, since none could load a library.
#
#   QRSCAN_GEM_PLATFORM=x86_64-linux-gnu gem build qrcode-barcode-scanner.gemspec
#
# scripts/ruby-gem.py inspect holds the same values as this file.
require_relative 'lib/qrcode_barcode_scanner/version'

platform = ENV.fetch('QRSCAN_GEM_PLATFORM', '')
raise 'QRSCAN_GEM_PLATFORM names the platform of the one native library this gem carries' if platform.empty?

Gem::Specification.new do |spec|
  spec.name = 'qrcode-barcode-scanner'
  spec.version = QrcodeBarcodeScanner::VERSION
  spec.platform = Gem::Platform.new(platform)
  spec.authors = ['QR Code AI']
  spec.summary = 'Read QR codes and barcodes from an image in Ruby and Rails, offline.'
  spec.description = 'A QR code reader and barcode reader for photos, screenshots and uploads. Give it the ' \
                     'bytes of a PNG, JPEG, WebP or GIF file and get the text, the format and the position ' \
                     'of each code: QR Code, Micro QR, Data Matrix, Aztec, PDF417, EAN-13, UPC-A, Code 128 ' \
                     'and more. The decoder is a native library inside the gem: nothing else to install, ' \
                     'no account and no network call.'
  # MIT AND Apache-2.0 AND ISC: the native library holds the MIT engine, its Apache-2.0 parts and its
  # ISC part, all at once (LICENSE-NOTES.md). RubyGems takes one SPDX identifier per entry, not an
  # expression.
  spec.licenses = %w[MIT Apache-2.0 ISC]
  spec.homepage = 'https://qrcode-ai.com/en-US/qr-code-scanner/sdk/ruby'
  spec.metadata = {
    'homepage_uri' => 'https://qrcode-ai.com/en-US/qr-code-scanner/sdk/ruby',
    'documentation_uri' => 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/bindings/ruby/README.md',
    'changelog_uri' => 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md',
    'wiki_uri' => 'https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner',
    'source_code_uri' => 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust',
    'bug_tracker_uri' => 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues',
    'rubygems_mfa_required' => 'true'
  }
  # The oldest Ruby line its maintainers still support, 3.3, up to the last line the ffi gem
  # ships native builds for.
  spec.required_ruby_version = '>= 3.3'
  # The first RubyGems that tells a glibc Linux (-gnu) from a musl one: an older one could pick
  # this gem's library on Alpine, where it cannot load.
  spec.required_rubygems_version = '>= 3.3.22'
  spec.add_dependency 'ffi', '~> 1.17'
  spec.files = Dir.glob('lib/**/*', File::FNM_DOTMATCH).select { |path| File.file?(path) }.sort +
               %w[README.md LICENSE LICENSE-NOTES.md LICENSE-APACHE-2.0 NOTICE THIRD-PARTY.md]
  spec.require_paths = ['lib']
end
