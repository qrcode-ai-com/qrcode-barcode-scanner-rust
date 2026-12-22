package com.qrcodeai.consumer.jitpack

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

/** Scans the shared mixed fixture through the app's own code, one test per profile. */
@RunWith(AndroidJUnit4::class)
class MixedScanTest {
    private fun fixture(name: String = MixedScan.FIXTURE): ByteArray =
        InstrumentationRegistry.getInstrumentation().targetContext.assets
            .open(name).use { it.readBytes() }

    @Test
    fun fastProfileReturnsBothContents() {
        assertEquals(MixedScan.expected, MixedScan.contents(fixture(), "fast"))
    }

    @Test
    fun fullProfileReturnsBothContents() {
        assertEquals(MixedScan.expected, MixedScan.contents(fixture(), "full"))
    }

    @Test
    fun frameProfileReturnsBothContents() {
        assertEquals(MixedScan.expected, MixedScan.contents(fixture(), "frame"))
    }

    /** The photo of the package's page: docs/assets/scenes/market.jpg. */
    @Test
    fun onePhotoGivesItsFiveCodes() {
        val expected = setOf(
            "qr_code" to "https://qrcode-ai.com",
            "data_matrix" to "CRATE-07",
            "aztec" to "PAID 14.50",
            "ean13" to "2400612002405",
            "code128" to "48120612",
        )
        assertEquals(expected, MixedScan.contents(fixture("market.jpg"), "fast"))
    }

    /** The photo without a code of the same page: docs/assets/readme/objects/coffee-without-code.jpg. */
    @Test
    fun aPhotoWithoutACodeIsAnEmptyReport() {
        assertEquals(emptySet<Pair<String, String>>(), MixedScan.contents(fixture("coffee-without-code.jpg"), "fast"))
    }
}
