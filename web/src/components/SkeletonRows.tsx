interface SkeletonRowsProps {
  count?: number;
}

export function SkeletonRows({ count = 6 }: SkeletonRowsProps) {
  return (
    <div aria-busy="true" aria-label="Cargando resultados">
      {Array.from({ length: count }).map((_, i) => (
        <div key={i} className="skeleton-row">
          <div className="row-check">
            <div className="skel" style={{ width: 15, height: 15 }} />
          </div>
          <div className="skel" style={{ width: 48, height: 42 }} />
          <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
            <div
              className="skel"
              style={{ width: `${55 + ((i * 13) % 30)}%`, height: 16 }}
            />
            <div
              className="skel"
              style={{ width: `${35 + ((i * 17) % 25)}%`, height: 12 }}
            />
            <div style={{ display: "flex", gap: 6 }}>
              <div className="skel" style={{ width: 84, height: 20 }} />
              <div className="skel" style={{ width: 64, height: 20 }} />
              <div className="skel" style={{ width: 96, height: 20 }} />
            </div>
          </div>
          <div style={{ display: "flex", flexDirection: "column", gap: 7 }}>
            <div className="skel" style={{ width: 92, height: 13 }} />
            <div className="skel" style={{ width: 68, height: 19 }} />
          </div>
          <div
            style={{
              display: "flex",
              flexDirection: "column",
              alignItems: "flex-end",
              gap: 7,
            }}
          >
            <div className="skel" style={{ width: 112, height: 28 }} />
            <div className="skel" style={{ width: 128, height: 26 }} />
          </div>
        </div>
      ))}
    </div>
  );
}
