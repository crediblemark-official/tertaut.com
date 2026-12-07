package com.tertaut.sdk;

import java.nio.charset.StandardCharsets;
import java.security.KeyFactory;
import java.security.PublicKey;
import java.security.Signature;
import java.security.spec.X509EncodedKeySpec;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.Base64;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Zero-dependency Ed25519 offline license lease verifier for JVM (Java 17+) and Kotlin/Android.
 */
public final class TertautOfflineVerifier {

    // RFC 8410 SPKI DER prefix for raw 32-byte Ed25519 public key
    private static final byte[] ED25519_SPKI_PREFIX = new byte[] {
        0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00
    };

    public record SignedLicenseLease(String format, String payloadB64, String signatureB64) {}

    public record VerifyResult(
        boolean valid,
        boolean inGracePeriod,
        String payloadJson,
        String reason
    ) {}

    private TertautOfflineVerifier() {}

    public static VerifyResult verifyOffline(
        SignedLicenseLease lease,
        String publicKeyB64,
        String currentHwid,
        String currentDomain,
        Instant now
    ) {
        if (lease == null || !"json".equals(lease.format())) {
            return new VerifyResult(false, false, null, "USE_JSON_FORMAT_FOR_JVM_SDK");
        }

        byte[] rawPub;
        byte[] payloadBytes;
        byte[] sigBytes;
        try {
            rawPub = decodeBase64Flexible(publicKeyB64);
            if (rawPub.length != 32) {
                return new VerifyResult(false, false, null, "INVALID_PUBLIC_KEY");
            }
            payloadBytes = decodeBase64Flexible(lease.payloadB64());
            sigBytes = decodeBase64Flexible(lease.signatureB64());
        } catch (IllegalArgumentException e) {
            return new VerifyResult(false, false, null, "INVALID_BASE64");
        }

        try {
            byte[] spki = new byte[ED25519_SPKI_PREFIX.length + rawPub.length];
            System.arraycopy(ED25519_SPKI_PREFIX, 0, spki, 0, ED25519_SPKI_PREFIX.length);
            System.arraycopy(rawPub, 0, spki, ED25519_SPKI_PREFIX.length, rawPub.length);

            KeyFactory kf = KeyFactory.getInstance("Ed25519");
            PublicKey pubKey = kf.generatePublic(new X509EncodedKeySpec(spki));
            Signature sig = Signature.getInstance("Ed25519");
            sig.initVerify(pubKey);
            sig.update(payloadBytes);
            if (!sig.verify(sigBytes)) {
                return new VerifyResult(false, false, null, "INVALID_SIGNATURE");
            }
        } catch (Exception e) {
            return new VerifyResult(false, false, null, "VERIFICATION_ERROR:" + e.getMessage());
        }

        String json = new String(payloadBytes, StandardCharsets.UTF_8);

        String leaseHwid = extractJsonString(json, "hwid");
        if (leaseHwid != null && currentHwid != null && !leaseHwid.equals(currentHwid)) {
            return new VerifyResult(false, false, null, "HWID_MISMATCH");
        }

        String leaseDomain = extractJsonString(json, "domain");
        if (leaseDomain != null && currentDomain != null && !leaseDomain.equals(currentDomain)) {
            return new VerifyResult(false, false, null, "DOMAIN_MISMATCH");
        }

        Instant checkNow = now != null ? now : Instant.now();
        String expiresAtRaw = extractJsonString(json, "expires_at");
        if (expiresAtRaw != null) {
            Instant expiresAt = Instant.parse(expiresAtRaw);
            long graceDays = extractJsonLong(json, "grace_period_days", 0L);
            Instant hardDeadline = expiresAt.plus(graceDays, ChronoUnit.DAYS);
            if (checkNow.isAfter(hardDeadline)) {
                return new VerifyResult(false, false, null, "LEASE_EXPIRED");
            }
            if (checkNow.isAfter(expiresAt)) {
                return new VerifyResult(true, true, json, null);
            }
        }

        return new VerifyResult(true, false, json, null);
    }

    static byte[] decodeBase64Flexible(String input) {
        String cleaned = input.trim().replace('-', '+').replace('_', '/');
        int mod = cleaned.length() % 4;
        if (mod > 0) {
            cleaned = cleaned + "=".repeat(4 - mod);
        }
        return Base64.getDecoder().decode(cleaned);
    }

    private static String extractJsonString(String json, String field) {
        Pattern p = Pattern.compile("\"" + Pattern.quote(field) + "\"\\s*:\\s*(null|\"([^\"]*)\")");
        Matcher m = p.matcher(json);
        if (!m.find()) {
            return null;
        }
        return "null".equals(m.group(1)) ? null : m.group(2);
    }

    private static long extractJsonLong(String json, String field, long fallback) {
        Pattern p = Pattern.compile("\"" + Pattern.quote(field) + "\"\\s*:\\s*(\\d+)");
        Matcher m = p.matcher(json);
        if (!m.find()) {
            return fallback;
        }
        return Long.parseLong(m.group(1));
    }
}
