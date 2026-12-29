export function SkeletonRows({ count = 6 }: { count?: number }) {
  return (
    <div className="feed-list" aria-busy="true" aria-label="Cargando resultados">
      {Array.from({ length: count }).map((_, i) => (
        <div
          key={i}
          className="feed-row"
          style={{ cursor: "default", pointerEvents: "none" }}
        >
          <div className="skel" style={{ width: 15, height: 15, marginTop: 6 }} />
          <div className="skel" style={{ width: 38, height: 28 }} />
          <div style={{ display: "flex", flexDirection: "column", gap: 9 }}>
            <div className="skel" style={{ width: `${52 + ((i * 11) % 30)}%`, height: 17 }} />
            <div className="skel" style={{ width: `${38 + ((i * 15) % 24)}%`, height: 13 }} />
            <div style={{ display: "flex", gap: 8 }}>
              <div className="skel" style={{ width: 82, height: 20 }} />
              <div className="skel" style={{ width: 68, height: 20 }} />
            </div>
          </div>
          <div className="feed-actions">
            <div className="skel" style={{ width: 108, height: 30 }} />
            <div className="skel" style={{ width: 92, height: 26 }} />
          </div>
        </div>
      ))}
    </div>
  );
}
