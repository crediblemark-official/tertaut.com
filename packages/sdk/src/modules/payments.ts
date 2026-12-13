import type { TertautExecutor } from "../types";

export interface CreateManagedPaymentOptions {
  amount: number;
  currency?: "IDR" | "USD" | string;
  orderId?: string;
  description?: string;
  customerEmail?: string;
  paymentMethod?: "qris" | "va" | "ewallet" | "retail" | "card" | string;
  expiresInHours?: number;
  successReturnUrl?: string;
  cancelReturnUrl?: string;
  testMode?: boolean;
}

export interface ManagedPaymentCreateResult {
  payment_id: string;
  order_id?: string | null;
  amount: number;
  fee: number;
  net_amount: number;
  currency: string;
  payment_link_url: string;
  status: string;
  mode: string;
  expires_at: string;
}

export interface ManagedPaymentRecord {
  paymentId: string;
  orderId?: string | null;
  description?: string | null;
  amount: number;
  fee: number;
  netAmount: number;
  currency: string;
  paymentLinkUrl: string;
  mode: string;
  status: string;
  paidAt?: string | null;
  expiresAt: string;
}

export class PaymentsModule {
  constructor(private readonly executor: TertautExecutor) {}

  private authHeaders(extra?: Record<string, string>): Record<string, string> {
    return {
      "x-api-key": this.executor.apiKey,
      ...(extra || {}),
    };
  }

  public async create(options: CreateManagedPaymentOptions): Promise<ManagedPaymentCreateResult> {
    if (!options || !Number.isFinite(options.amount) || options.amount <= 0) {
      throw new Error("[Tertaut SDK] amount must be a positive integer.");
    }
    return this.executor.requestJson<ManagedPaymentCreateResult>("/v1/payments", {
      method: "POST",
      headers: this.authHeaders({ "Content-Type": "application/json" }),
      body: JSON.stringify(options),
    });
  }

  public async get(paymentId: string): Promise<{ payment: ManagedPaymentRecord }> {
    return this.executor.requestJson<{ payment: ManagedPaymentRecord }>(
      `/v1/payments/${encodeURIComponent(paymentId.trim())}`,
      { method: "GET", headers: this.authHeaders() }
    );
  }

  public async list(query?: { status?: string; mode?: "live" | "sandbox" }): Promise<{
    payments: ManagedPaymentRecord[];
    balance: {
      availableCents: number;
      pendingCents: number;
      heldCents: number;
      payoutsCents: number;
    };
  }> {
    const params = new URLSearchParams();
    if (query?.status) params.set("status", query.status);
    if (query?.mode) params.set("mode", query.mode);
    const qs = params.toString() ? `?${params.toString()}` : "";
    return this.executor.requestJson(`/v1/payments${qs}`, {
      method: "GET",
      headers: this.authHeaders(),
    });
  }

  public async simulate(
    paymentId: string,
    outcome: "paid" | "failed"
  ): Promise<{ ok: boolean; paymentId: string; status: string }> {
    return this.executor.requestJson(
      `/v1/payments/${encodeURIComponent(paymentId.trim())}/simulate`,
      {
        method: "POST",
        headers: this.authHeaders({ "Content-Type": "application/json" }),
        body: JSON.stringify({ outcome }),
      }
    );
  }
}
