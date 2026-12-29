import * as Popover from "@radix-ui/react-popover";
import { Check, ChevronDown, Globe, MapPin, Search, X } from "lucide-react";
import { useMemo, useState } from "react";
import type { CountryInfo, FacetItem } from "../types";

interface CountryPickerProps {
  countries: CountryInfo[];
  dbCounts: FacetItem[];
  value: string;
  onChange: (slug: string) => void;
}

export function CountryPicker({
  countries,
  dbCounts,
  value,
  onChange,
}: CountryPickerProps) {
  const [open, setOpen] = useState(false);
  const [search, setSearch] = useState("");

  const countMap = useMemo(() => {
    const m = new Map<string, number>();
    for (const item of dbCounts) {
      m.set(item.value.toLowerCase(), item.count);
    }
    return m;
  }, [dbCounts]);

  const currentLabel = useMemo(() => {
    if (value === "all") return "Global";
    return countries.find((c) => c.slug === value)?.label ?? value;
  }, [countries, value]);

  const grouped = useMemo(() => {
    const q = search.trim().toLowerCase();
    const map = new Map<string, { slug: string; label: string; count: number }[]>();
    for (const c of countries) {
      if (
        q &&
        !c.label.toLowerCase().includes(q) &&
        !c.slug.toLowerCase().includes(q) &&
        !c.region.toLowerCase().includes(q)
      ) {
        continue;
      }
      const count =
        countMap.get(c.label.toLowerCase()) ??
        countMap.get(c.slug.toLowerCase()) ??
        (c.slug === "usa" ? countMap.get("usa") ?? 0 : 0) ??
        (c.slug === "uk" ? countMap.get("uk") ?? 0 : 0) ??
        0;
      const list = map.get(c.region) ?? [];
      list.push({ slug: c.slug, label: c.label, count });
      map.set(c.region, list);
    }
    return Array.from(map.entries());
  }, [countries, countMap, search]);

  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <button
          type="button"
          className={`picker-trigger ${value !== "all" ? "active" : ""}`}
          aria-label="Seleccionar país"
        >
          <Globe size={14} style={{ color: "var(--ink-2)" }} />
          <span>{currentLabel}</span>
          <ChevronDown size={13} style={{ color: "var(--ink-3)" }} />
        </button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content className="popover-panel" align="start" sideOffset={6}>
          <div className="popover-search">
            <Search size={13} style={{ color: "var(--ink-3)" }} />
            <input
              autoFocus
              placeholder="Buscar entre 62 países..."
              value={search}
              onChange={(e) => setSearch(e.target.value)}
            />
            {search && (
              <button
                type="button"
                className="btn btn-ghost btn-icon"
                style={{ width: 22, height: 22 }}
                onClick={() => setSearch("")}
              >
                <X size={12} />
              </button>
            )}
          </div>
          <div className="popover-list">
            <button
              type="button"
              className={`popover-option ${value === "all" ? "selected" : ""}`}
              onClick={() => {
                onChange("all");
                setOpen(false);
                setSearch("");
              }}
            >
              <span>Global / Todos los países</span>
              {value === "all" && <Check size={13} />}
            </button>
            {grouped.map(([region, items]) => (
              <div key={region}>
                <div className="popover-group-title">{region}</div>
                {items.map((item) => (
                  <button
                    key={item.slug}
                    type="button"
                    className={`popover-option ${value === item.slug ? "selected" : ""}`}
                    onClick={() => {
                      onChange(item.slug);
                      setOpen(false);
                      setSearch("");
                    }}
                  >
                    <span>{item.label}</span>
                    <span
                      className="mono"
                      style={{
                        fontSize: 11.5,
                        color: item.count > 0 ? "var(--sage)" : "var(--ink-3)",
                      }}
                    >
                      {item.count > 0 ? item.count : value === item.slug ? "✓" : ""}
                    </span>
                  </button>
                ))}
              </div>
            ))}
          </div>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}

interface CityPickerProps {
  cities: FacetItem[];
  suggestedCities: string[];
  countryLabel?: string;
  value: string;
  onChange: (city: string) => void;
}

export function CityPicker({
  cities,
  suggestedCities,
  countryLabel,
  value,
  onChange,
}: CityPickerProps) {
  const [open, setOpen] = useState(false);
  const [draft, setDraft] = useState("");

  const { dbFiltered, catalogFiltered } = useMemo(() => {
    const q = draft.trim().toLowerCase();
    const dbF = q
      ? cities.filter((c) => c.value.toLowerCase().includes(q))
      : cities;
    const seen = new Set(dbF.map((c) => c.value.toLowerCase()));
    const catF = suggestedCities
      .filter((name) => !seen.has(name.toLowerCase()))
      .filter((name) => !q || name.toLowerCase().includes(q));
    return { dbFiltered: dbF, catalogFiltered: catF };
  }, [cities, suggestedCities, draft]);

  const applyCustom = () => {
    const v = draft.trim();
    if (v) {
      onChange(v);
      setOpen(false);
      setDraft("");
    }
  };

  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <button
          type="button"
          className={`picker-trigger ${value ? "active" : ""}`}
          aria-label="Seleccionar o escribir ciudad"
        >
          <MapPin size={14} style={{ color: "var(--ink-2)" }} />
          <span>{value || "Ciudad"}</span>
          {value ? (
            <span
              role="button"
              tabIndex={0}
              onClick={(e) => {
                e.stopPropagation();
                onChange("");
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.stopPropagation();
                  onChange("");
                }
              }}
              style={{ display: "inline-flex", color: "var(--ink-3)" }}
              aria-label="Quitar ciudad"
            >
              <X size={12} />
            </span>
          ) : (
            <ChevronDown size={13} style={{ color: "var(--ink-3)" }} />
          )}
        </button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content className="popover-panel" align="start" sideOffset={6}>
          <div className="popover-search">
            <MapPin size={13} style={{ color: "var(--ink-3)" }} />
            <input
              autoFocus
              placeholder={
                countryLabel
                  ? `Ciudad en ${countryLabel} o cualquiera...`
                  : "Escribe cualquier ciudad del mundo..."
              }
              value={draft}
              onChange={(e) => setDraft(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  applyCustom();
                }
              }}
            />
          </div>
          <div className="popover-list">
            {draft.trim() && (
              <button
                type="button"
                className="popover-option selected"
                onClick={applyCustom}
              >
                <span>Usar ciudad &quot;{draft.trim()}&quot;</span>
                <span className="mono" style={{ fontSize: 11, color: "var(--ink-3)" }}>
                  Enter
                </span>
              </button>
            )}
            {value && (
              <button
                type="button"
                className="popover-option"
                onClick={() => {
                  onChange("");
                  setOpen(false);
                }}
              >
                <span>Cualquier ciudad</span>
              </button>
            )}
            {dbFiltered.length > 0 && (
              <>
                <div className="popover-group-title">Con ofertas guardadas</div>
                {dbFiltered.map((c) => (
                  <button
                    key={c.value}
                    type="button"
                    className={`popover-option ${value.toLowerCase() === c.value.toLowerCase() ? "selected" : ""}`}
                    onClick={() => {
                      onChange(c.value);
                      setOpen(false);
                      setDraft("");
                    }}
                  >
                    <span>{c.value}</span>
                    <span className="mono" style={{ fontSize: 11.5, color: "var(--sage)" }}>
                      {c.count}
                    </span>
                  </button>
                ))}
              </>
            )}
            {catalogFiltered.length > 0 && (
              <>
                <div className="popover-group-title">
                  {countryLabel ? `Ciudades de ${countryLabel}` : "Ciudades sugeridas"}
                </div>
                {catalogFiltered.map((name) => (
                  <button
                    key={name}
                    type="button"
                    className={`popover-option ${value.toLowerCase() === name.toLowerCase() ? "selected" : ""}`}
                    onClick={() => {
                      onChange(name);
                      setOpen(false);
                      setDraft("");
                    }}
                  >
                    <span>{name}</span>
                  </button>
                ))}
              </>
            )}
          </div>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
