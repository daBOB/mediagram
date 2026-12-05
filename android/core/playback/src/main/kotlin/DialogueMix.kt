package playback

// Android's channel order: 5.1 is FL FR FC LFE BL BR, 7.1 adds SL SR.
private const val FL = 0
private const val FR = 1
private const val FC = 2
private const val BL = 4
private const val BR = 5
private const val SL = 6
private const val SR = 7

/**
 * Stereo weights that fold a 5.1 or 7.1 stream into a dialogue-first front pair.
 * Voice sits at [voice] (1.0 by default), above the usual 0.707 centre mix, so speech
 * stays clear over effects. Surrounds come in below the standard mix at [surround],
 * and the LFE is left out because a stereo pair has no bass channel to carry it.
 *
 * Returns two rows, left then right, each [inputChannels] long, or null for any other count.
 */
internal fun dialogueWeights(inputChannels: Int, voice: Float, surround: Float): Array<FloatArray>? {
    if (inputChannels != 6 && inputChannels != 8) return null
    val left = FloatArray(inputChannels)
    val right = FloatArray(inputChannels)
    left[FL] = 1f
    right[FR] = 1f
    left[FC] = voice
    right[FC] = voice
    left[BL] = surround
    right[BR] = surround
    if (inputChannels == 8) {
        left[SL] = surround
        right[SR] = surround
    }
    return arrayOf(left, right)
}
