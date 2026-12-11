/**
 * Modul Server-to-Server (S2S) Admin API.
 * Digunakan oleh backend pengembang dengan Project API Key (`tt_live_...` / `tt_test_...`).
 */

import { verifyWebhookSignature } from "../utils/crypto";
import type {
  TertautExecutor,
  S2SIssueOptions,
  S2SIssueBatchOptions,
  S2SRevokeOptions,
  S2SRevokeBatchOptions,
  S2STransferOptions,
  S2SWebhookCreateOptions,
  S2SEventsFilter,
} from "../types";

export interface S2SExecutor extends TertautExecutor {}

const enc = encodeURIComponent;

export class S2SModule {
  constructor(private ctx: S2SExecutor) {}

  private authHeaders(): HeadersInit {
    return {
      Authorization: `Bearer ${this.ctx.apiKey}`,
      "x-tertaut-api-key": this.ctx.apiKey,
      "Content-Type": "application/json",
    };
  }

  private unsupported(method: string): never {
    throw new Error(
      `[Tertaut SDK] s2s.${method} is not available in Tertaut v3. Use Dashboard Control Plane or POST /v1/licenses/issue.`
    );
  }

  private async post(path: string, body?: any, method = "POST"): Promise<any> {
    return this.ctx.requestJson(path, {
      method,
      headers: this.authHeaders(),
      body: body ? JSON.stringify(body) : undefined,
    });
  }

  /** Ambil profil builder pemilik secret key. */
  public async info(): Promise<any> {
    this.unsupported("info");
  }

  /** Verifikasi & sinkronisasi konfigurasi produk S2S. */
  public products = {
    verify: async (appId?: string): Promise<any> =>
      this.ctx.requestJson(`/v1/products/${enc(appId || this.ctx.appId)}/verify`, {
        method: "GET",
        headers: this.authHeaders(),
      }),
    sync: async (payload: Record<string, any>, appId?: string): Promise<any> =>
      this.post(`/v1/products/${enc(appId || this.ctx.appId)}/sync`, payload),
    getPublicKey: async (appId?: string): Promise<any> =>
      this.ctx.requestJson(`/v1/products/${enc(appId || this.ctx.appId)}/public-key`, {
        method: "GET",
        headers: this.authHeaders(),
      }),
  };

  /** Manajemen Aplikasi di bawah builder. */
  public apps = {
    list: async (_mode?: "live" | "sandbox"): Promise<any> => this.unsupported("apps.list"),
    get: async (_appId: string): Promise<any> => this.unsupported("apps.get"),
  };

  /** Operasi Lisensi Server-to-Server. */
  public licenses = {
    list: async (_filter?: {
      appId?: string;
      status?: "ACTIVE" | "REVOKED" | "EXPIRED";
      limit?: number;
    }): Promise<any> => this.unsupported("licenses.list"),

    issue: async (options: S2SIssueOptions): Promise<any> =>
      this.post("/v1/licenses/issue", {
        appId: options.appId || this.ctx.appId,
        customerEmail: options.customerEmail,
        maxSeats: (options as any).seats ?? (options as any).maxSeats,
        expiresInDays: options.grantDays ?? (options as any).expiresInDays,
        features: (options as any).features,
      }),

    issueBatch: async (_options: S2SIssueBatchOptions): Promise<any> =>
      this.unsupported("licenses.issueBatch"),

    revoke: async (_options: S2SRevokeOptions): Promise<any> => this.unsupported("licenses.revoke"),

    revokeBatch: async (_options: S2SRevokeBatchOptions): Promise<any> =>
      this.unsupported("licenses.revokeBatch"),

    seats: async (_licenseKey: string): Promise<any> => this.unsupported("licenses.seats"),

    releaseSeat: async (_options: { licenseKey: string; hwid: string }): Promise<any> =>
      this.unsupported("licenses.releaseSeat"),

    recover: async (_licenseKey: string): Promise<any> => this.unsupported("licenses.recover"),

    transfer: async (_options: S2STransferOptions): Promise<any> =>
      this.unsupported("licenses.transfer"),

    events: async (_filter?: S2SEventsFilter): Promise<any> => this.unsupported("licenses.events"),
  };

  /** Manajemen Webhooks Lifecycle S2S. */
  public webhooks = {
    list: async (): Promise<any> => this.unsupported("webhooks.list"),
    create: async (_options: S2SWebhookCreateOptions): Promise<any> =>
      this.unsupported("webhooks.create"),
    update: async (_id: string, _patch: Partial<S2SWebhookCreateOptions>): Promise<any> =>
      this.unsupported("webhooks.update"),
    delete: async (_id: string): Promise<any> => this.unsupported("webhooks.delete"),
    rotateSecret: async (_id: string): Promise<any> => this.unsupported("webhooks.rotateSecret"),
    test: async (_id: string): Promise<any> => this.unsupported("webhooks.test"),
    verifySignature: (rawBody: string, signature: string, secret: string): Promise<boolean> =>
      verifyWebhookSignature(rawBody, signature, secret),
  };
}
