package ui

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import catalog.CatalogUiState
import catalog.MenuScreen
import catalog.libraryTallyLines
import data.CatalogEnrichmentState
import system.FetchViewModel
import ui.chrome.BrowseActions
import ui.chrome.LibraryScaffold
import ui.chrome.ProfileBarState
import ui.chrome.pageTurn
import ui.common.LibraryPositions
import ui.common.MenuActions
import ui.common.settings.SettingsSection
import ui.settings.SettingsScreen
import ui.settings.TmdbKeyScreen

/**
 * Settings, System and the TMDB key screen — split out of
 * [LibraryBranches]'s own `when` once it grew past what one screen's worth
 * of branches should carry. Settings/System render without
 * [LibraryScaffold] entirely (the approved mockups have no bar, and
 * [ui.settings.SettingsIndex] is their own rail-equivalent); the key screen
 * still keeps it, the same as every other pushed frame.
 */
@Composable
internal fun MenuBranch(
    menuScreen: MenuScreen,
    at: LibraryPositions,
    catalogState: CatalogUiState,
    fetchState: CatalogEnrichmentState,
    fetchViewModel: FetchViewModel,
    menuActions: MenuActions,
    profileBar: ProfileBarState,
    browse: BrowseActions,
) {
    when (menuScreen) {
        // Settings and System draw no bar of their own, so the whole screen
        // is the page, and it turns as the web's settings page does.
        MenuScreen.System ->
            Box(Modifier.pageTurn()) {
                SettingsScreen(
                    initial = SettingsSection.SYSTEM,
                    leavesFromSection = true,
                    tally = libraryTallyLines(catalogState.shelvesOrEmpty()),
                    onLeave = at::pop,
                )
            }

        // Troubleshooting is a funstation's page; a phone has no doctor to show, so it opens Settings.
        MenuScreen.Settings, MenuScreen.Troubleshooting ->
            Box(Modifier.pageTurn()) {
                SettingsScreen(
                    initial = null,
                    leavesFromSection = false,
                    tally = libraryTallyLines(catalogState.shelvesOrEmpty()),
                    onLeave = at::pop,
                )
            }

        // A film page's own "Raise the cache budget" link — the
        // same direct-section shape MenuScreen.System already uses.
        MenuScreen.Storage ->
            Box(Modifier.pageTurn()) {
                SettingsScreen(
                    initial = SettingsSection.STORAGE,
                    leavesFromSection = true,
                    tally = libraryTallyLines(catalogState.shelvesOrEmpty()),
                    onLeave = at::pop,
                )
            }

        // Through LibraryBranch's scaffold, which turns its own page.
        MenuScreen.TmdbKey ->
            LibraryBranch(destinationOf(menuScreen), menuActions, profileBar, browse, at, at::pop) {
                TmdbKeyScreen(hasKey = fetchState.hasKey, onSave = fetchViewModel::saveKey)
            }
    }
}

/** The bar's own destination for a menu screen: Storage is Settings opened at one section, so the bar names it Settings. */
internal fun destinationOf(screen: MenuScreen): Destination =
    when (screen) {
        MenuScreen.System -> Destination.System
        MenuScreen.TmdbKey -> Destination.TmdbKey
        MenuScreen.Settings, MenuScreen.Storage, MenuScreen.Troubleshooting -> Destination.Settings
    }
