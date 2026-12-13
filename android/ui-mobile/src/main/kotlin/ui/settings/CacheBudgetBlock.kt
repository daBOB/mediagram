package ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import ui.chrome.CatalogueTextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.hilt.lifecycle.viewmodel.compose.hiltViewModel
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import designsystem.LocalCatalogueTones
import designsystem.Spacing
import model.heldOfBudget
import model.humanSize
import system.CacheBudgetViewModel
import system.cacheBudgetChoices
import ui.components.Block
import ui.components.LedgerEntry

/**
 * The cache block of Settings: what is held against the allowance, as a
 * ledger row with its own thin accent meter, then the allowance as a row of
 * choices. Choosing a smaller one frees the difference at once — the line
 * under the choices says so before anyone taps — and the Held row shows it
 * on the next read.
 */
@Composable
internal fun CacheBudgetBlock() {
    val viewModel: CacheBudgetViewModel = hiltViewModel()
    val occupancy by viewModel.state.collectAsStateWithLifecycle()
    val failure by viewModel.failure.collectAsStateWithLifecycle()
    // CacheSection triggers the read once, for every cache block sharing
    // this ViewModel; a second LaunchedEffect(Unit) here would read twice.
    Column(verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
        val current = occupancy
        if (current == null) {
            Block(heading = "Cache", rows = emptyList<Pair<String, String?>>())
            if (failure == null) Text("Reading the cache…", style = MaterialTheme.typography.bodySmall)
        }
        failure?.let {
            Text(it, style = MaterialTheme.typography.bodySmall)
            CatalogueTextButton(onClick = viewModel::refresh) { Text("Try again") }
        }
        if (current == null) return@Column
        val fraction = if (current.budgetBytes > 0) current.heldBytes.toFloat() / current.budgetBytes else 0f
        Block(
            heading = "Cache",
            rows = listOf(LedgerEntry("Held", heldOfBudget(current.heldBytes, current.budgetBytes), meterFraction = fraction)),
        )
        if (current.fellBack) {
            Text(
                "Could not use the chosen location; using ${current.volumeLabel} instead.",
                style = MaterialTheme.typography.bodySmall,
            )
        }
        Column(modifier = Modifier.padding(top = Spacing.large), verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
            Text(text = "Budget", style = MaterialTheme.typography.bodyMedium)
            FlowRow(
                modifier = Modifier.selectableGroup(),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                val choices = cacheBudgetChoices(current.capBytes)
                for (bytes in choices) {
                    // Whole sizes: "1 GB" beside "16 GB", not "1.0 GB".
                    val size = humanSize(bytes).replace(".0 ", " ")
                    // The top is all this volume can spare, free space and what is already held together, so it
                    // says so; a bare "184 GB" read oddly above "65 GB free".
                    val label = if (bytes == choices.last()) "All ($size)" else size
                    SettingsChip(text = label, selected = bytes == current.budgetBytes, onClick = { viewModel.choose(bytes) })
                }
            }
            Text(
                "A smaller budget removes what no longer fits, right away.",
                style = MaterialTheme.typography.bodySmall,
                color = LocalCatalogueTones.current.quiet,
            )
        }
    }
}
