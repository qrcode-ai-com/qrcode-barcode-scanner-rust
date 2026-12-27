#
# qr_barcode_scanner — Flutter/iOS plugin podspec.
# The native code is the Rust crate in ../rust, compiled into a static lib by
# cargokit's build_pod.sh (the `script_phase` below) and force-loaded into the
# app. Classes/dummy_file.c is empty: CocoaPods makes a framework only for a pod
# that has a source file, and the real symbols come from the Rust .a.
#
# Flutter 3.44 and later take the package through Swift Package Manager instead
# (ios/qr_barcode_scanner/, which the release adds: scripts/flutter-swift-package.py).
# This file serves the apps that build with CocoaPods.
#
require 'yaml'

# The pod's version is the package's own, read from ../pubspec.yaml when
# CocoaPods evaluates this file: an app's Podfile.lock records it, and the
# version once spelled here stayed at 0.4.0 while the package moved on.
# `xtask sync-version` holds the pubspec to the workspace version. CocoaPods
# evaluates a podspec from its own directory, so the path also resolves when
# __dir__ is unset.
pubspec = YAML.safe_load(File.read(File.expand_path('../pubspec.yaml', __dir__)))

Pod::Spec.new do |s|
  s.name             = 'qr_barcode_scanner'
  s.version          = pubspec.fetch('version')
  s.summary          = 'Read QR codes and barcodes from images and camera frames, on the device.'
  s.description      = <<-DESC
The iOS part of the qr_barcode_scanner Flutter plugin. Its native Rust engine reads QR Code,
Data Matrix, PDF417, EAN, UPC, Code 128 and more, offline.
                       DESC
  s.homepage         = 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust'
  s.license          = { :file => '../LICENSE' }
  s.author           = { 'SuperNovae' => 'contact@qrcode-ai.com' }
  s.module_name      = 'qrcode_ai_scanner'

  s.source           = { :path => '.' }
  s.source_files = 'Classes/**/*'
  s.dependency 'Flutter'
  s.platform = :ios, '13.0'
  s.swift_version = '5.0'

  # Build the Rust static lib before compiling, then force-load it so the FFI
  # symbols survive dead-stripping. Args: <relative rust dir> <lib name>.
  s.script_phase = {
    :name => 'Build Rust library',
    :script => 'sh "$PODS_TARGET_SRCROOT/../cargokit/build_pod.sh" ../rust qrcode_ai_scanner',
    :execution_position => :before_compile,
    :input_files => ['${BUILT_PRODUCTS_DIR}/cargokit_phony'],
    :output_files => ['${PODS_CONFIGURATION_BUILD_DIR}/${PRODUCT_NAME}/libqrcode_ai_scanner.a'],
  }
  s.pod_target_xcconfig = {
    'DEFINES_MODULE' => 'YES',
    # Flutter.framework does not contain an i386 slice.
    'EXCLUDED_ARCHS[sdk=iphonesimulator*]' => 'i386',
    'OTHER_LDFLAGS' => '-force_load ${PODS_CONFIGURATION_BUILD_DIR}/${PRODUCT_NAME}/libqrcode_ai_scanner.a',
  }
end
