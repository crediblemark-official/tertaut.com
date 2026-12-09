import { apiJson, extractApiError } from "./api";

export async function runSandboxSimulation(
  appId: string,
  currentMode: string | undefined,
  switchMode: (m: "live" | "test") => Promise<void>,
  loadOverview: () => Promise<void>,
  showToast: (m: string, v?: "success" | "error") => void
) {
  try {
    const data = await apiJson<any>("/v1/checkout/complete", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId,
        customerEmail: `pembeli.${Math.floor(Math.random() * 900 + 100)}@contoh.id`,
        paymentMethod: "qris",
        testMode: true,
      }),
    });
    showToast(`Simulasi Test Mode sukses: ${data.licenseKey || "lisensi terbit"}`);
    if (currentMode !== "test") await switchMode("test");
    await loadOverview();
  } catch (e: any) {
    showToast(extractApiError(e?.message, "Gagal menjalankan simulasi"), "error");
  }
}
