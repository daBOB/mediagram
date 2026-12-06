package ui.player

import player.PlayerViewModel
import player.chooseAudioTrack
import player.chooseDeinterlace
import player.chooseFraming
import player.chooseSound
import player.soundMode
import player.createListAndAdd
import player.chooseSubtitleLanguage
import player.nudgeSubtitleOffset
import player.onTogetherButton
import player.previous
import player.resetSubtitleOffset
import player.restart
import player.setInList
import player.setKidsMark
import player.setSpeed
import player.setSubtitleBacking
import player.setSubtitleSize
import player.toggleSubtitles
import player.markScene
import player.toggleWatchlist

/**
 * The card's and its menus' actions over [PlayerViewModel] and the card's
 * own [PlayerCardState]; the card and its menus stay plain functions of
 * what they are handed, with no `PlayerViewModel` of their own.
 */
internal fun playerCardActions(
    viewModel: PlayerViewModel,
    card: PlayerCardState,
    onToggleStats: () -> Unit,
    onEnterPip: (() -> Unit)?,
    onPlayOnTv: (() -> Unit)?,
    drivesTv: Boolean = false,
): PlayerCardActions =
    PlayerCardActions(
        onRestart = viewModel::restart,
        onPrevious = viewModel::previous,
        onNext = viewModel::playNext,
        onToggleSubtitles = viewModel::toggleSubtitles,
        onOpenMenu = card::toggle,
        onToggleStats = onToggleStats,
        onEpisodes = card::toggleSidebar,
        onEnterPip = onEnterPip,
        onAnchor = card::anchor,
        focusOf = card::focusOf,
        onTogether = viewModel::onTogetherButton,
        onPlayOnTv = onPlayOnTv,
        drivesTv = drivesTv,
        soundOffered = true,
    )

/** Every write a card menu makes — kept as the one place that names them. */
internal fun PlayerViewModel.cardMenuActions(): CardMenuActions =
    CardMenuActions(
        onSpeed = this::setSpeed,
        onAudio = this::chooseAudioTrack,
        onSubtitle = this::chooseSubtitleLanguage,
        onSize = this::setSubtitleSize,
        onBacking = this::setSubtitleBacking,
        onNudge = this::nudgeSubtitleOffset,
        onResetOffset = this::resetSubtitleOffset,
        onFraming = this::chooseFraming,
        onDeinterlace = this::chooseDeinterlace,
        sound = SoundMenu(soundMode, ::chooseSound),
    )

/** The marks' writes for the top bar's [PlayerMarks], beside the card's, so the screen hands over one call. */
internal fun PlayerViewModel.marksActions(): PlayerMarksActions =
    PlayerMarksActions(
        onToggleWatchlist = this::toggleWatchlist,
        onKidsMark = this::setKidsMark,
        onSetInList = this::setInList,
        onCreateList = this::createListAndAdd,
        onMarkScene = this::markScene,
    )
