// Excerpt from LUHVERES STUDIO 0.2.0 — ui/src/destek.ts, lines 57-74 (unchanged; "..." = omitted).
// Alıntı: ui/src/destek.ts, satır 57-74 (değiştirilmedi).

/** E-postaya ve panoya giden tanılama satırları (kişisel bilgi ve anahtar yok). */
export async function tanilama(ref: string): Promise<string> {
  return [
    `Ref: ${ref}`,
    `LUHVERES STUDIO ${await surum()}`,
    `UI: ${DIL}`,
    `Mac: ${CIHAZ.islemci ?? "?"} · ${CIHAZ.bellekGb ?? "?"} GB`,
  ].join("\n");
}

/** "Sorun bildir" e-postası: konu numaralı, gövdede kısa şablon + tanılama. Adres yoksa null. */
export function postaBaglantisi(ref: string, tani: string, sablon: { konu: string; govde: string }): string | null {
  const a = DESTEK.eposta.trim();
  if (!a) return null;
  const konu = `[${ref}] ${sablon.konu}`;
  const govde = `${sablon.govde}\n\n— — —\n${tani}\n`;
  return `mailto:${a}?subject=${encodeURIComponent(konu)}&body=${encodeURIComponent(govde)}`;
}
