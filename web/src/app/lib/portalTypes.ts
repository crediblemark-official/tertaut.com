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
