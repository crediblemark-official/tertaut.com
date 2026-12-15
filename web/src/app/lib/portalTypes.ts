export interface ActivationItem {
  id: string;
  hwidHash: string;
  deviceName?: string | null;
  lastValidatedAt: string;
}

export interface LicenseItem {
  id: string;
  licenseKey: string;
  status: string;
  maxSeats: number;
  expiresAt?: string | null;
  appId: string;
  activations: ActivationItem[];
}

export interface PortalInvoice {
  id: string;
  source: string;
  title: string;
  reference: string | null;
  provider: string;
  amount: number;
  currency: string;
  status: string;
  createdAt: string;
}

export interface PortalRelease {
  id: string;
  appId: string;
  productName: string;
  version: string;
  platform: string;
  artifactUrl: string;
  sha256: string | null;
  notes: string | null;
  createdAt: string;
}
