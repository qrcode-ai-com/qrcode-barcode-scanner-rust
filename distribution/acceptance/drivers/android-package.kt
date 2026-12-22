// Destination acceptance, Android library: scan one image with the three profiles through the
// library the app installed and write one JSON report per profile in the app's own files, for
// `scripts/destination-acceptance.py reports` to judge on the host.
//
// It is an instrumented test of an app that added the library (tests/consumers/jitpack-android is
// one), with the staged fixture, blank.png and not-an-image.png in the app's assets. Each report is
// the text the engine returned, unchanged. blank.json and not-an-image.json say how the library
// answers the two edge inputs, with the report or with {"refused": "the message"}. This program
// judges nothing.
package com.qrcodeai.consumer.jitpack

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.json.JSONObject
import org.junit.Test
import org.junit.runner.RunWith
import uniffi.qrcode_ai_scanner_uniffi.ScanBindingException
import uniffi.qrcode_ai_scanner_uniffi.scan

@RunWith(AndroidJUnit4::class)
class AcceptanceTest {
    @Test
    fun writeTheReports() {
        val app = InstrumentationRegistry.getInstrumentation().targetContext
        val out = File(app.filesDir, "acceptance").apply { mkdirs() }
        fun image(name: String): ByteArray = app.assets.open(name).use { it.readBytes() }

        for (profile in listOf("fast", "frame", "full")) {
            File(out, "$profile.json").writeText(scan(image("mixed-code128-qr.png"), profile, budgetMs = 0uL))
        }
        for (name in listOf("blank", "not-an-image")) {
            val answer = try {
                scan(image("$name.png"), "full", budgetMs = 0uL)
            } catch (error: ScanBindingException) {
                JSONObject().put("refused", error.toString()).toString()
            }
            File(out, "$name.json").writeText(answer)
        }
    }
}
