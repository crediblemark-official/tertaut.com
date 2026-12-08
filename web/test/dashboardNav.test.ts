import { describe, expect, it } from "bun:test";
import {
  CUSTOMERS_SUB_TABS,
  DIST_SUB_TABS,
  LICENSE_SUB_TABS,
  MONETIZATION_SUB_TABS,
  SETTINGS_SUB_TABS,
  WS_NAV_ITEMS,
} from "../src/app/lib/dashboardNav";

describe("dashboardNav 4-pillar architecture", () => {
  it("exposes all 4 core pillars plus overview & settings", () => {
    const ids = WS_NAV_ITEMS.map((item) => item.id);
    expect(ids).toEqual([
      "overview",
      "monetization",
      "customers",
      "licensing",
      "distribution",
      "settings",
    ]);
    const licensingItem = WS_NAV_ITEMS.find((item) => item.id === "licensing");
    expect(licensingItem?.badge).toBe("OPSIONAL");
  });

  it("keeps global payment connectors out of product monetization and keeps metering/resellers in customers", () => {
    expect(MONETIZATION_SUB_TABS.map((t) => t.id)).toEqual(["plans"]);
    expect(CUSTOMERS_SUB_TABS.map((t) => t.id)).toEqual([
      "customers",
      "entitlements",
      "metering",
      "resellers",
    ]);
    expect(LICENSE_SUB_TABS.map((t) => t.id)).toEqual(["keys", "airgap", "policy"]);
    expect(DIST_SUB_TABS.map((t) => t.id)).toEqual(["proxy", "releases", "outbound"]);
    expect(SETTINGS_SUB_TABS.map((t) => t.id)).toEqual([
      "general",
      "import",
      "domains",
      "audit",
      "sso",
    ]);
  });
});
