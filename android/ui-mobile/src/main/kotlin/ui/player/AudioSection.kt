package ui.player

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import data.settings.SoundMode
import designsystem.Spacing
import playback.AudioOption
import player.hint
import player.label

/**
 * The Audio menu's rows — already built and labelled by
 * `playback.audioOptions`, so this is only the same radio-row shape
 * the other menus use. The list arrives empty for a single track, which is
 * not a choice anyone can make, and the menu then leaves these rows out.
 */
@Composable
fun AudioSection(options: List<AudioOption>, onChosen: (AudioOption) -> Unit) {
    Column(modifier = Modifier.fillMaxWidth().padding(top = Spacing.medium)) {
        Text("Audio", style = MaterialTheme.typography.titleMedium)
        for (option in options) {
            AudioOptionRow(option = option, onClick = { onChosen(option) })
        }
    }
}

@Composable
private fun AudioOptionRow(option: AudioOption, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .selectable(selected = option.selected, role = Role.RadioButton, onClick = onClick)
            .heightIn(min = MIN_TARGET)
            .padding(vertical = Spacing.small),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = option.selected, onClick = null)
        Text(option.text, modifier = Modifier.padding(start = Spacing.small))
    }
}

/**
 * The device's sound choice under the track list. It is its own section
 * because the choice belongs to the device that plays the sound, not to the
 * film; a radio row's hint sits under its label so each choice says what it does.
 */
@Composable
fun SoundSection(mode: SoundMode, onChosen: (SoundMode) -> Unit) {
    Column(modifier = Modifier.fillMaxWidth().padding(top = Spacing.medium)) {
        Text("Sound", style = MaterialTheme.typography.titleMedium)
        for (choice in SoundMode.entries) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .selectable(selected = choice == mode, role = Role.RadioButton, onClick = { onChosen(choice) })
                    .heightIn(min = MIN_TARGET)
                    .padding(vertical = Spacing.small),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                RadioButton(selected = choice == mode, onClick = null)
                Column(modifier = Modifier.padding(start = Spacing.small)) {
                    Text(choice.label)
                    Text(choice.hint, style = MaterialTheme.typography.bodySmall)
                }
            }
        }
    }
}
