/** A round button that reports held / released, however the finger leaves it. */
export function HoldButton({ label, held, onHold }: { label: string; held: boolean; onHold: (on: boolean) => void }) {
  return (
    <button
      className={`pad-btn${held ? " pad-btn-held" : ""}`}
      onPointerDown={(e) => {
        e.currentTarget.setPointerCapture(e.pointerId);
        onHold(true);
      }}
      onPointerUp={() => onHold(false)}
      onPointerCancel={() => onHold(false)}
    >
      {label}
    </button>
  );
}
