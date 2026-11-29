export const SUPPORTED_PAYOUT_CHANNELS = new Set([
  "BCA",
  "BNI",
  "BRI",
  "MANDIRI",
  "PERMATA",
  "BSI",
  "CIMB",
  "BNC",
  "MEGA",
  "BJB",
  "BTPN",
  "BTPN_SYARIAH",
  "MANDIRI_SYR",
  "MANDIRI_TASPEN",
  "SAHABAT_SAMPOERNA",
  "DANA",
  "GOPAY",
  "OVO",
  "LINKAJA",
  "SHOPEEPAY",
]);

export const EWALLET_PAYOUT_CHANNELS = new Set(["DANA", "GOPAY", "OVO", "LINKAJA", "SHOPEEPAY"]);

/** Rentang panjang digit resmi nomor rekening per bank Indonesia. */
export const BANK_ACCOUNT_DIGIT_RULES: Record<string, [min: number, max: number]> = {
  BCA: [10, 10],
  BNI: [10, 10],
  MANDIRI: [13, 13],
  BRI: [13, 17],
  PERMATA: [10, 10],
  BSI: [10, 10],
  CIMB: [10, 14],
};

export function normalizeAccountHolderName(name: string): string {
  return String(name || "")
    .normalize("NFKC")
    .toLowerCase()
    .replace(/[.,'`’"]/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}

export function isAccountHolderNameMatch(
  accountHolderName?: string | null,
  expectedName?: string | null
): boolean {
  const normalizedHolder = normalizeAccountHolderName(accountHolderName || "");
  const normalizedExpected = normalizeAccountHolderName(expectedName || "");
  return Boolean(normalizedHolder && normalizedExpected && normalizedHolder === normalizedExpected);
}

export interface ValidatedDisbursementAccount {
  bankCode: string;
  accountNumber: string;
  accountHolderName: string;
  eWalletType?: string;
  phoneNumber?: string;
}

export function validateDisbursementAccountInput(input: {
  bankCode?: string;
  accountNumber?: string;
  accountHolderName?: string;
  eWalletType?: string;
  phoneNumber?: string;
  builderName?: string | null;
}): { ok: true; account: ValidatedDisbursementAccount } | { ok: false; error: string } {
  const normalizedCode = (input.bankCode || "").trim().toUpperCase().replace(/^ID_/, "");
  if (!normalizedCode || !SUPPORTED_PAYOUT_CHANNELS.has(normalizedCode)) {
    return {
      ok: false,
      error: `Kanal pencairan "${input.bankCode || ""}" belum didukung.`,
    };
  }

  const holderName = (input.accountHolderName || "").trim();
  if (holderName.length < 3 || !/[a-zA-Z\p{L}]/u.test(holderName) || /^[0-9]+$/.test(holderName)) {
    return {
      ok: false,
      error:
        "Nama pemilik rekening wajib diisi dengan nama lengkap yang valid (minimal 3 karakter).",
    };
  }

  if (input.builderName && !isAccountHolderNameMatch(holderName, input.builderName)) {
    return {
      ok: false,
      error: `Nama pemilik rekening ("${holderName}") harus sama dengan nama profil builder Anda ("${input.builderName}").`,
    };
  }

  const isEwallet = EWALLET_PAYOUT_CHANNELS.has(normalizedCode);
  let normalizedAccount = (input.accountNumber || "").trim();

  if (isEwallet) {
    const rawDigits = (normalizedAccount || input.phoneNumber || "").replace(/[^0-9]/g, "");
    const formatted = rawDigits.startsWith("08")
      ? `62${rawDigits.slice(1)}`
      : rawDigits.startsWith("8")
        ? `62${rawDigits}`
        : rawDigits;
    if (!/^628\d{7,12}$/.test(formatted)) {
      return {
        ok: false,
        error: `Pencairan ke ${normalizedCode} wajib menggunakan nomor HP valid (contoh: 6281234567890 atau 081234567890).`,
      };
    }
    normalizedAccount = formatted;
  } else {
    const digitsOnly = normalizedAccount.replace(/[\s-]/g, "");
    if (!/^\d+$/.test(digitsOnly)) {
      return {
        ok: false,
        error: "Nomor rekening bank hanya boleh berisi angka (0-9).",
      };
    }
    const [minLen, maxLen] = BANK_ACCOUNT_DIGIT_RULES[normalizedCode] || [8, 18];
    if (digitsOnly.length < minLen || digitsOnly.length > maxLen) {
      const lengthLabel = minLen === maxLen ? `${minLen} digit` : `${minLen}-${maxLen} digit`;
      return {
        ok: false,
        error: `Nomor rekening bank ${normalizedCode} wajib terdiri dari ${lengthLabel}.`,
      };
    }
    normalizedAccount = digitsOnly;
  }

  return {
    ok: true,
    account: {
      bankCode: normalizedCode,
      accountNumber: normalizedAccount,
      accountHolderName: holderName,
      eWalletType: input.eWalletType || (isEwallet ? normalizedCode : undefined),
      phoneNumber: input.phoneNumber || (isEwallet ? normalizedAccount : undefined),
    },
  };
}

/**
 * Mengembalikan rekening penerima hanya jika lengkap dan nama rekening
 * cocok dengan nama profil builder (tanpa fallback nama palsu).
 */
export function resolveDisbursementAccount(
  builder:
    | {
        name?: string | null;
        disbursementAccount?: {
          bankCode?: string;
          accountNumber?: string;
          accountHolderName?: string;
          eWalletType?: string;
          phoneNumber?: string;
        } | null;
      }
    | null
    | undefined
): {
  bankCode: string;
  accountNumber: string;
  accountHolderName: string;
} | null {
  const acc = builder?.disbursementAccount;
  const holder = acc?.accountHolderName?.trim();

  if (!acc?.accountNumber || !acc?.bankCode || !holder) {
    return null;
  }

  if (builder?.name && !isAccountHolderNameMatch(holder, builder.name)) {
    return null;
  }

  return {
    bankCode: acc.bankCode,
    accountNumber: acc.accountNumber,
    accountHolderName: holder,
  };
}
