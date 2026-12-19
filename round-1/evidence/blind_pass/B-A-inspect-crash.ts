// Probe: inspect still walks very deep lines and reports depth without throwing.
import { inspect } from "$TMPDIR/…";

function nest(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"k":${text}}`;
  return text;
}

const out = [];
for (const levels of [5_000, 50_000]) {
  const started = Date.now();
  try {
    const seen = inspect(nest(levels));
    out.push({
      levels,
      threw: false,
      depth: seen.depth,
      loose: seen.loose.length,
      retained: seen.loose.reduce((sum, item) => sum + item.path.length, 0),
      ms: Date.now() - started,
    });
  } catch (error) {
    out.push({ levels, threw: true, error: String(error), ms: Date.now() - started });
  }
}
console.log(JSON.stringify(out, null, 2));
