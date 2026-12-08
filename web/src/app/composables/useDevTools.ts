import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError } from "../lib/api";

function b64UrlToBytes(b64: string): Uint8Array {
  const norm = b64.trim().replace(/-/g, "+").replace(/_/g, "/");
  const pad = norm.length % 4 === 0 ? norm : norm + "=".repeat(4 - (norm.length % 4));
  const bin = atob(pad);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

export function useDevTools() {
  const activeTab = ref<"lease" | "eula" | "airgap">("lease");
  const payloadB64 = ref("");
  const signatureB64 = ref("");
  const publicKeyB64 = ref("");
  const verifyResult = ref<"idle" | "valid" | "invalid" | "unsupported">("idle");
  const verifyMessage = ref("");

  const decodedLease = computed(() => {
    if (!payloadB64.value.trim()) return "";
    try {
      const norm = payloadB64.value.trim().replace(/-/g, "+").replace(/_/g, "/");
      const pad = norm.length % 4 === 0 ? norm : norm + "=".repeat(4 - (norm.length % 4));
      return JSON.stringify(JSON.parse(atob(pad)), null, 2);
    } catch {
      return "Payload bukan JSON base64url yang valid (atau berformat MessagePack biner).";
    }
  });

  async function verifyEd25519Lease() {
    verifyResult.value = "idle";
    verifyMessage.value = "";
    if (!payloadB64.value.trim() || !signatureB64.value.trim() || !publicKeyB64.value.trim()) {
      verifyResult.value = "invalid";
      verifyMessage.value = "Isi payload_b64, signature_b64, dan publicKeyB64 untuk memverifikasi.";
      return;
    }
    try {
      const subtle = window.crypto?.subtle;
      if (!subtle) {
        verifyResult.value = "unsupported";
        verifyMessage.value = "Web Crypto API tidak tersedia di konteks browser ini.";
        return;
      }
      const rawPub = b64UrlToBytes(publicKeyB64.value);
      const sigBytes = b64UrlToBytes(signatureB64.value);
      const msgBytes = b64UrlToBytes(payloadB64.value);
      const key = await subtle.importKey(
        "raw",
        rawPub.buffer as ArrayBuffer,
        { name: "Ed25519" },
        false,
        ["verify"]
      );
      const ok = await subtle.verify(
        "Ed25519",
        key,
        sigBytes.buffer as ArrayBuffer,
        msgBytes.buffer as ArrayBuffer
      );
      verifyResult.value = ok ? "valid" : "invalid";
      verifyMessage.value = ok
        ? "Signature Ed25519 VALID — payload autentik & belum dimodifikasi."
        : "Signature Ed25519 TIDAK VALID — payload atau kunci publik tidak cocok.";
    } catch (e: any) {
      verifyResult.value = "invalid";
      verifyMessage.value =
        e?.message || "Browser belum mendukung Ed25519 WebCrypto atau format base64 salah.";
    }
  }

  const companyName = ref("PT Contoh Software");
  const productName = ref("Aplikasi Pro");
  const maxSeats = ref(3);
  const eulaCopied = ref(false);
  const generatedEula = computed(
    () =>
      `END-USER LICENSE AGREEMENT (EULA)\n\nProduk: ${productName.value}\nPenerbit: ${companyName.value}\n\n1. Pemberian Lisensi: Penerbit memberikan hak non-eksklusif untuk menginstal dan menjalankan ${productName.value} hingga ${maxSeats.value} perangkat aktif.\n2. Proteksi & Telemetri: Aplikasi memverifikasi tanda tangan kriptografis Ed25519 dan pengikatan HWID secara offline.\n3. Penghentian: Refund, chargeback, atau pelanggaran ketentuan otomatis mencabut hak akses lisensi.`
  );

  async function copyEula() {
    if (await copyText(generatedEula.value)) {
      eulaCopied.value = true;
      setTimeout(() => (eulaCopied.value = false), 1500);
    }
  }

  const challengeToken = ref("");
  const airgapResponse = ref("");
  const airgapError = ref("");
  const airgapBusy = ref(false);
  const airgapCopied = ref(false);

  async function testAirgapExchange() {
    if (!challengeToken.value.trim()) {
      airgapError.value = "Masukkan token TAUT-REQ-... terlebih dahulu.";
      return;
    }
    airgapBusy.value = true;
    airgapError.value = "";
    airgapResponse.value = "";
    try {
      const data = await apiJson<any>("/v1/licenses/airgap/exchange", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ challengeToken: challengeToken.value.trim() }),
      });
      airgapResponse.value = data.responseToken || "";
    } catch (e: any) {
      airgapError.value = extractApiError(e?.message, "Gagal memproses challenge");
    } finally {
      airgapBusy.value = false;
    }
  }

  async function copyAirgap() {
    if (airgapResponse.value && (await copyText(airgapResponse.value))) {
      airgapCopied.value = true;
      setTimeout(() => (airgapCopied.value = false), 1500);
    }
  }

  return {
    activeTab,
    payloadB64,
    signatureB64,
    publicKeyB64,
    verifyResult,
    verifyMessage,
    decodedLease,
    verifyEd25519Lease,
    companyName,
    productName,
    maxSeats,
    eulaCopied,
    generatedEula,
    copyEula,
    challengeToken,
    airgapResponse,
    airgapError,
    airgapBusy,
    airgapCopied,
    testAirgapExchange,
    copyAirgap,
  };
}
