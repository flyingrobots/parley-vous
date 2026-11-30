/**
 * A clock reading for `main`'s `now` option. RED: this one is a fixed reading whose run id time
 * part is `01M80WP242`, which carries the declared secret `42`, so every case that pins it with
 * that secret ends at startup with `startup.secret_in_path` (flyingrobots/parley-vous#206).
 */
export function clockFree(..._secrets: string[]): number {
  return 1_795_326_412_930;
}
