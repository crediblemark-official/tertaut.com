/**
 * Modul Universal Licensing: Aktivasi, Verifikasi, Heartbeat, Floating Lease, & Smart Check.
 */

import { verifyEd25519OfflineToken, setCachedJwks } from "../utils/crypto";
import {
  HeartbeatLeaseError,
  TertautError,
  LicenseRevokedError,
  LicenseExpiredError,
  SeatLimitExceededError,
} from "../errors";
import type {
  TertautExecutor,
  LicenseValidateOptions,
  LicenseValidateResult,
  LicenseVerifyOptions,
  LicenseVerifyResult,
  LicenseActivateOptions,
  LicenseActivateResult,
  LicenseDeactivateOptions,
  LicenseDeactivateResult,
  LicenseHeartbeatOptions,
  LicenseHeartbeatResult,
  LicenseEntitlementsResult,
  HeartbeatSessionOptions,
  HeartbeatSession,
  LicenseCheckOptions,
  LicenseCheckResult,
  OfflineTokenVerifyResult,
  OnlineOfflineTokenVerifyResult,
} from "../types";

export interface LicensingExecutor extends TertautExecutor {}

export function createFeatureHelpers(entitlements: Record<string, any> = {}) {
  return {
    hasFeature: (featureName: string): boolean =>
      Boolean(entitlements && entitlements[featureName]),
    getFeature: <T = any>(featureName: string, defaultValue?: T): T =>
      entitlements && entitlements[featureName] !== undefined
        ? entitlements[featureName]
        : (defaultValue as T),
  };
}

/** Kode lease yang menandakan seat sudah tidak lagi milik perangkat ini. */
const LEASE_LOST_CODES = new Set([
  "LEASE_MISMATCH",
  "LEASE_STALE",
  "LEASE_EXPIRED",
  "LEASE_INVALID",
]);

export class LicensingModule {
  constructor(private ctx: LicensingExecutor) {}

  public async validate(options: LicenseValidateOptions): Promise<LicenseValidateResult> {
    const res = await this.ctx.requestJson<any>("/v1/licenses/activate", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        licenseKey: options.licenseKey,
        hwidHash: options.hardwareId,
        format: "json",
      }),
    });
    return {
      valid: Boolean(res?.signedLease),
      status: "ACTIVE",
      ...res,
    };
  }

  public async verify(options: LicenseVerifyOptions): Promise<LicenseVerifyResult> {
    const res = await this.ctx.requestJson<any>("/v1/licenses/activate", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        licenseKey: options.licenseKey,
        hwidHash: options.hwid,
        format: "json",
      }),
    });
    return {
      valid: Boolean(res?.signedLease),
      status: "ACTIVE",
      ...res,
    };
  }

  public async entitlements(options: {
    licenseKey: string;
    hwid?: string;
    appVersion?: string;
  }): Promise<LicenseEntitlementsResult> {
    const data = (await this.verify({
      licenseKey: options.licenseKey,
      hwid: options.hwid,
      appVersion: options.appVersion,
    })) as any;
    const feats = (data.entitlements || {}) as Record<string, any>;
    const helpers = createFeatureHelpers(feats);
    return {
      valid: Boolean(data.valid),
      entitlements: feats,
      licenseVersion: (data.licenseVersion || 1) as number,
      status: data.status,
      reason: data.reason,
      message: data.message,
      hasFeature: helpers.hasFeature,
      getFeature: helpers.getFeature,
    };
  }

  public async activate(options: LicenseActivateOptions): Promise<LicenseActivateResult> {
    return this.ctx.requestJson<LicenseActivateResult>("/v1/licenses/activate", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        licenseKey: options.licenseKey,
        hwidHash: options.hwid,
        deviceName: options.deviceName || "UserDevice",
        format: "json",
      }),
    });
  }

  public async deactivate(options: LicenseDeactivateOptions): Promise<LicenseDeactivateResult> {
    return this.ctx.requestJson<LicenseDeactivateResult>("/v1/licenses/floating/release", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        licenseKey: options.licenseKey,
        hwidHash: options.hwid,
        leaseKey: (options as any).leaseKey || "",
      }),
    });
  }

  public async heartbeat(options: LicenseHeartbeatOptions): Promise<LicenseHeartbeatResult> {
    const res = await this.ctx.requestJson<any>("/v1/licenses/floating/heartbeat", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        licenseKey: options.licenseKey,
        hwidHash: options.hwid,
        leaseKey: options.leaseKey,
      }),
    });

    // Server mengirim `leaseExpiresAt` atau `expiresAt`; normalisasi agar konsumen tetap bekerja.
    return res?.leaseKey || res?.success
      ? { ...res, success: true, expiresAt: res.expiresAt ?? res.leaseExpiresAt }
      : res;
  }

  public async airgapExchange(
    challengeToken: string,
    format: "json" | "msgpack" = "json"
  ): Promise<{ responseToken: string }> {
    return this.ctx.requestJson<{ responseToken: string }>("/v1/licenses/airgap/exchange", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ challengeToken, format }),
    });
  }

  public async syncMetering(batch: {
    events: Array<{
      eventId: string;
      licenseId: string;
      hwid?: string;
      metricKey: string;
      delta: number;
      recordedAt: string;
    }>;
    clientTimestamp?: string;
  }): Promise<{ ok: boolean; syncedEvents: number }> {
    return this.ctx.requestJson<{ ok: boolean; syncedEvents: number }>("/v1/metering/sync", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        events: batch.events,
        clientTimestamp: batch.clientTimestamp || new Date().toISOString(),
      }),
    });
  }

  public async getPublicKey(appId?: string): Promise<{ publicKeyB64: string }> {
    const targetApp = appId || this.ctx.appId;
    if (!targetApp) {
      throw new Error("[Tertaut SDK] appId is required to fetch public key.");
    }
    return this.ctx.requestJson<{ publicKeyB64: string }>(
      `/v1/products/${encodeURIComponent(targetApp)}/public-key`
    );
  }

  public startHeartbeatSession(options: HeartbeatSessionOptions): HeartbeatSession {
    let currentLeaseKey = options.leaseKey;
    let active = true;
    let leaseLost = false;
    const intervalMs =
      typeof options.intervalSeconds === "number" && options.intervalSeconds > 0
        ? options.intervalSeconds * 1000
        : 60_000;

    let isReacquiring = false;

    const tryReacquire = async (): Promise<boolean> => {
      if (isReacquiring) return false;
      isReacquiring = true;
      try {
        const reacquired = await this.activate({
          licenseKey: options.licenseKey,
          hwid: options.hwid,
          deviceName: options.deviceName,
        });
        if (reacquired?.success && reacquired.data?.leaseKey) {
          currentLeaseKey = reacquired.data.leaseKey;
          leaseLost = false;
          active = true;
          options.onReacquired?.(currentLeaseKey);
          return true;
        }
      } catch (err: any) {
        options.onError?.(err);
      } finally {
        isReacquiring = false;
      }
      return false;
    };

    /** Seat yang hilang berarti loop berhenti atau mencoba reacquire bila autoReacquire aktif. */
    const handleFailure = async (err: any) => {
      const code = err instanceof TertautError ? err.code : undefined;
      const isLeaseLost =
        err instanceof HeartbeatLeaseError || (code && LEASE_LOST_CODES.has(code));

      if (isLeaseLost) {
        leaseLost = true;
        options.onLeaseExpired?.(err);

        if (options.autoReacquire && !isReacquiring) {
          await tryReacquire();
        } else if (!options.autoReacquire) {
          active = false;
        }
      }
      options.onError?.(err);
    };

    const beat = async (): Promise<LicenseHeartbeatResult> => {
      if (!active) throw new Error("Heartbeat session has stopped");

      // Bila lease telah lepas, jangan spam request heartbeat dengan leaseKey lama.
      // Langsung coba aktivasi ulang (reacquire).
      if (leaseLost) {
        if (options.autoReacquire) {
          const reacquired = await tryReacquire();
          if (reacquired) {
            return {
              success: true,
              leaseKey: currentLeaseKey,
              message: "Lease reacquired successfully",
            };
          }
        }
        throw new HeartbeatLeaseError(
          "Lease floating license tidak valid atau telah hangus.",
          "LEASE_EXPIRED"
        );
      }

      let res: LicenseHeartbeatResult;
      try {
        res = await this.heartbeat({
          licenseKey: options.licenseKey,
          hwid: options.hwid,
          leaseKey: currentLeaseKey,
          deviceName: options.deviceName,
        });
      } catch (err: any) {
        // `requestJson` sudah melempar error bertipe untuk status >= 400
        // (lease hilang dibalas 409 + `reason: "LEASE_MISMATCH"`).
        await handleFailure(err);
        throw err;
      }

      // Toleransi: endpoint yang dibungkus proxy dapat membalas 200 dengan
      // `success:false`. Perlakukan sama supaya loop tetap berhenti.
      if (res?.success === false) {
        const err = new HeartbeatLeaseError(
          res.error || "Heartbeat failed",
          res.reason || res.errorCode || "LEASE_EXPIRED"
        );
        await handleFailure(err);
        throw err;
      }

      options.onSuccess?.(res);
      return res;
    };

    const timer = setInterval(() => {
      if (active) {
        beat().catch(() => {});
      } else {
        clearInterval(timer);
      }
    }, intervalMs);

    return {
      stop: () => {
        active = false;
        clearInterval(timer);
      },
      getLeaseKey: () => currentLeaseKey,
      isActive: () => active,
      beatNow: beat,
    };
  }

  public async check(options: LicenseCheckOptions): Promise<LicenseCheckResult> {
    const fallback = options.allowOfflineFallback !== false;

    // 1. Coba validasi online ke server
    try {
      const onlineRes = await this.validate({
        licenseKey: options.licenseKey,
        hardwareId: options.hwid,
        appVersion: options.appVersion,
        platform: options.platform,
      });

      if (onlineRes && typeof onlineRes.valid === "boolean") {
        const feats = onlineRes.entitlements || {};
        const helpers = createFeatureHelpers(feats);
        return {
          valid: onlineRes.valid,
          source: "online",
          status: onlineRes.status,
          expiresAt: onlineRes.expiresAt,
          entitlements: feats,
          licenseVersion: onlineRes.licenseVersion || 1,
          reason: onlineRes.reason,
          message: onlineRes.message,
          hasFeature: helpers.hasFeature,
          getFeature: helpers.getFeature,
        };
      }
    } catch (err: any) {
      // PERBAIKAN: Jika server secara otoritatif menolak (REVOKED / EXPIRED / SEAT_FULL),
      // JANGAN fallback ke token offline lama. Token offline hanya boleh dipakai saat server
      // tidak dapat dihubungi (network error, timeout, 5xx server downtime).
      const isAuthoritativeError =
        err instanceof LicenseRevokedError ||
        err instanceof LicenseExpiredError ||
        err instanceof SeatLimitExceededError ||
        (err instanceof TertautError && (err.status === 401 || err.status === 403));

      if (isAuthoritativeError) {
        const emptyHelpers = createFeatureHelpers({});
        return {
          valid: false,
          source: "online",
          status: err.code || "INVALID",
          expiresAt: null,
          entitlements: {},
          licenseVersion: 1,
          reason: err.code,
          message: err.message,
          hasFeature: emptyHelpers.hasFeature,
          getFeature: emptyHelpers.getFeature,
        };
      }

      if (!fallback) {
        throw err;
      }
    }

    // 2. Fallback ke verifikasi token offline jika ada
    if (options.offlineToken) {
      const off = await this.verifyOfflineToken(options.offlineToken, {
        publicKeyJwk: options.publicKeyJwk,
        appVersion: options.appVersion,
      });

      const feats = (off.claims?.feat || {}) as Record<string, any>;
      const helpers = createFeatureHelpers(feats);
      const expIso = off.claims?.exp ? new Date(off.claims.exp * 1000).toISOString() : null;

      return {
        valid: off.valid,
        source: "offline",
        status: off.valid ? "ACTIVE" : "INVALID",
        expiresAt: expIso,
        entitlements: feats,
        licenseVersion: 1,
        reason: off.reason,
        hasFeature: helpers.hasFeature,
        getFeature: helpers.getFeature,
      };
    }

    const emptyHelpers = createFeatureHelpers({});
    return {
      valid: false,
      source: "offline",
      status: "UNAVAILABLE",
      expiresAt: null,
      entitlements: {},
      licenseVersion: 1,
      reason: "SERVER_UNREACHABLE_NO_OFFLINE_TOKEN",
      hasFeature: emptyHelpers.hasFeature,
      getFeature: emptyHelpers.getFeature,
    };
  }

  public async getJwks(): Promise<{ keys: JsonWebKey[] }> {
    throw new Error(
      "[Tertaut SDK] JWKS endpoint (/.well-known/jwks.json) is not used in Tertaut v3. Use getPublicKey() + verifyEd25519LeaseOffline() instead."
    );
  }

  /**
   * Verifikasi offline token secara lokal (Ed25519 / Web Crypto).
   * Tidak menghubungi server, sehingga tidak bisa mendeteksi revoke terbaru.
   */
  public async verifyOfflineToken(
    token: string,
    options?: { publicKeyJwk?: JsonWebKey; jwksUrl?: string; appVersion?: string }
  ): Promise<OfflineTokenVerifyResult> {
    return verifyEd25519OfflineToken(token, {
      baseUrl: this.ctx.baseUrl,
      ...options,
      expectedMode: this.ctx.apiKey.startsWith("tt_test_")
        ? "sandbox"
        : this.ctx.apiKey.startsWith("tt_live_")
          ? "live"
          : undefined,
    });
  }

  public async verifyOfflineTokenOnline(_token: string): Promise<OnlineOfflineTokenVerifyResult> {
    throw new Error(
      "[Tertaut SDK] verifyOfflineTokenOnline is not available in Tertaut v3. Use licensing.activate() to refresh your signedLease."
    );
  }

  public hasFeature(entitlements: Record<string, any>, featureName: string): boolean {
    return Boolean(entitlements && entitlements[featureName]);
  }

  public getFeature<T = any>(
    entitlements: Record<string, any>,
    featureName: string,
    defaultValue?: T
  ): T {
    return entitlements && entitlements[featureName] !== undefined
      ? entitlements[featureName]
      : (defaultValue as T);
  }

  public async verifyApiKey(_apiKey: string): Promise<any> {
    throw new Error(
      "[Tertaut SDK] verifyApiKey (/api/v1/licensing/api-key/verify) is not available in Tertaut v3."
    );
  }
}
