// The walnut's voice on the TV: at a moment of the show he says one of his recorded lines. The lines and their
// list come from `/kopfnuss-host/` (recorded, not in git; a build without them has a silent host and the show
// plays on). What he has said is kept on the TV across nights, so a line does not come back before its time.

import { useEffect, useRef } from "react";
import type { Connection } from "../../net";
import type { FixNote } from "../../protocol/FixNote";
import type { Pause } from "../../protocol/Pause";
import type { KopfnussScene } from "../../protocol/KopfnussScene";
import type { PlayerInfo } from "../../protocol/PlayerInfo";
import { effectsGain, getSettings } from "../settings/tv-settings";
import { pickLine, remember, type HostLine, type Said } from "./host-lines";
import { fixMoment, hostMoment, introLength, keepsQuiet, pauseMoment, type HostMoment } from "./host-moments";

const STORE = "kopfnuss.host.said";
/** A line ends this long before the show moves on, so its last word is not cut. */
const LEAD_MS = 300;
/** Until when he is speaking, in the page's own clock: the stage moves his jaw only then. */
export const hostSpeaking = { until: 0 };

function saidSoFar(): Said {
  try {
    return JSON.parse(localStorage.getItem(STORE) ?? "{}") as Said;
  } catch {
    return {}; // a TV that keeps nothing: he may repeat himself there, the show still plays
  }
}

/** Lets a line die away quickly instead of chopping it. */
function hush(audio: HTMLAudioElement) {
  const step = audio.volume / 6;
  const down = setInterval(() => {
    audio.volume = Math.max(0, audio.volume - step);
    if (audio.volume > 0) return;
    clearInterval(down);
    audio.pause();
  }, 40);
}

/** Plays the host's lines for as long as Kopfnuss is on the TV. `note` is the Schiedsrichter's correction showing. */
export function useHostVoice(scene: KopfnussScene, players: PlayerInfo[], conn: Connection, note: FixNote | null, pause: Pause | null) {
  const lines = useRef<HostLine[] | null>(null);
  const before = useRef<KopfnussScene | null>(null);
  const handled = useRef(new Set<string>());
  const turns = useRef(new Map<string, number>());
  const playing = useRef<HTMLAudioElement | null>(null);
  const intro = useRef(0);
  // the show's first moment comes with the page, before his lines' list has arrived: it waits here for it
  const waiting = useRef<HostMoment | null>(null);
  const server = useRef(conn);
  server.current = conn;
  // a line held back for the sting is not said once the show has left the TV
  const mounted = useRef(true);
  // one show is one night, also when it runs past midnight
  const night = useRef(new Date().toLocaleDateString("sv"));

  /** Says a line for `moment`, if one fits and he is free to. */
  const say = (moment: HostMoment) => {
    const all = lines.current;
    if (!all || (playing.current && !playing.current.ended)) return; // he does not talk over himself
    const room = moment.until === undefined ? null : moment.until - server.current.serverNow() - LEAD_MS;
    const line = pickLine(all, moment, saidSoFar(), night.current, room, Math.random);
    if (!line) return;
    const audio = new Audio(`/kopfnuss-host/${line.file}`);
    audio.volume = Math.min(1, Math.max(0, effectsGain(getSettings())));
    playing.current = audio;
    audio
      .play()
      .then(() => {
        hostSpeaking.until = performance.now() + line.seconds * 1000;
        try {
          localStorage.setItem(STORE, JSON.stringify(remember(saidSoFar(), line, night.current)));
        } catch {
          // nothing to keep it in
        }
      })
      .catch(() => {
        if (playing.current === audio) playing.current = null; // a TV that will not play it stays silent
      });
  };

  /** Takes up a moment once: says its line now, or as soon as his lines' list is there. */
  const offer = (moment: HostMoment | null) => {
    if (!moment || handled.current.has(moment.key)) return;
    handled.current.add(moment.key);
    if (moment.everyOther) {
      const kind = moment.key.split(" ")[0];
      const turn = (turns.current.get(kind) ?? 0) + 1;
      turns.current.set(kind, turn);
      if (turn % 2 === 0) return;
    }
    if (moment.after) {
      const later = { ...moment, after: undefined };
      setTimeout(() => mounted.current && (lines.current ? say(later) : (waiting.current = later)), moment.after);
      return;
    }
    if (lines.current) say(moment);
    else waiting.current = moment;
  };

  useEffect(() => {
    let alive = true;
    mounted.current = true; // React's development mode runs this effect twice, cleanup between
    fetch("/kopfnuss-host/manifest.json")
      .then((r) => (r.ok ? r.json() : null))
      .then((list) => {
        if (!alive || !Array.isArray(list?.lines)) return;
        lines.current = list.lines;
        if (waiting.current) say(waiting.current);
        waiting.current = null;
      })
      .catch(() => {});
    return () => {
      alive = false;
      mounted.current = false;
      playing.current?.pause();
      hostSpeaking.until = 0;
    };
  }, []);

  useEffect(() => {
    const was = before.current;
    before.current = scene;
    if (was === scene) return;
    // read once, as the question comes up: later updates of the same question would measure what is left of it
    const lead = introLength(scene, conn.serverNow());
    if (lead !== null && (!was || introLength(was, 0) === null)) intro.current = lead;
    // an answer clock or a film has just started: he stops
    if (keepsQuiet(scene) && !(was && keepsQuiet(was))) {
      waiting.current = null;
      if (playing.current && !playing.current.ended) hush(playing.current);
      playing.current = null;
      hostSpeaking.until = 0;
    }
    offer(hostMoment(was, scene, players, intro.current));
  }, [scene, players, conn]);

  // a correction while the room answers on a clock goes by without a word
  useEffect(() => {
    if (!keepsQuiet(scene)) offer(fixMoment(note));
  }, [note?.until]);

  // the show stops for a phone that went away: he breaks off and speaks to it, clock or not, since it stands
  const moment = pauseMoment(pause);
  useEffect(() => {
    if (!moment) return;
    if (moment.key.startsWith("pause") && playing.current && !playing.current.ended) {
      hush(playing.current);
      playing.current = null;
    }
    offer(moment);
  }, [moment?.key]);
}
