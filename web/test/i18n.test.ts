import { describe, expect, it } from "bun:test";
import en from "../src/app/i18n/en.json";
import id from "../src/app/i18n/id.json";
import { useI18n } from "../src/app/composables/useI18n";

function collectLeafKeys(obj: Record<string, unknown>, prefix = ""): string[] {
  const keys: string[] = [];
  for (const [k, v] of Object.entries(obj)) {
    const path = prefix ? `${prefix}.${k}` : k;
    if (v && typeof v === "object" && !Array.isArray(v)) {
      keys.push(...collectLeafKeys(v as Record<string, unknown>, path));
    } else {
      keys.push(path);
    }
  }
  return keys.sort();
}

describe("i18n JSON dictionaries & composable", () => {
  it("keeps 100% key parity between id.json and en.json", () => {
    const idKeys = collectLeafKeys(id as Record<string, unknown>);
    const enKeys = collectLeafKeys(en as Record<string, unknown>);
    expect(idKeys).toEqual(enKeys);
    expect(idKeys.length).toBeGreaterThan(80);
  });

  it("defaults to id and switches cleanly to en", () => {
    const { locale, setLocale, t } = useI18n();
    expect(locale.value).toBe("id");
    expect(t("nav.products")).toBe("Lisensi");

    setLocale("en");
    expect(locale.value).toBe("en");
    expect(t("nav.products")).toBe("Licensing");

    setLocale("id");
  });
});
