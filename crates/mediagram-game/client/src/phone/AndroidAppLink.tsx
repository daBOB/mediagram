import { offersAndroidApp, offersBoardApp } from "./app-bridge";

/** For an Android phone or tablet in the browser (a tablet is offered Zeichenbrett too), on the join screen and in the lobby: a phone that joined before never sees the join screen again. */
export function AndroidAppLink() {
  if (!offersAndroidApp()) return null;
  return (
    <>
      <a className="app-install" href="/spieltisch.apk" download="Spieltisch.apk">
        Spieltisch-App installieren
      </a>
      {offersBoardApp() && (
        <a className="app-install" href="/zeichenbrett.apk" download="Zeichenbrett.apk">
          Zeichenbrett-App installieren
        </a>
      )}
    </>
  );
}
