import com.tertaut.sdk.TertautClient;
import com.tertaut.sdk.TertautOfflineVerifier;
import com.tertaut.sdk.TertautOfflineVerifier.SignedLicenseLease;
import com.tertaut.sdk.TertautOfflineVerifier.VerifyResult;

import java.nio.charset.StandardCharsets;
import java.security.KeyPair;
import java.security.KeyPairGenerator;
import java.security.PrivateKey;
import java.security.Signature;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.Arrays;
import java.util.Base64;

public final class TertautOfflineVerifierTest {

    public static void main(String[] args) throws Exception {
        KeyPairGenerator kpg = KeyPairGenerator.getInstance("Ed25519");
        KeyPair kp = kpg.generateKeyPair();

        // Extract raw 32-byte public key from 44-byte X.509 SPKI encoding
        byte[] spki = kp.getPublic().getEncoded();
        byte[] rawPub = Arrays.copyOfRange(spki, spki.length - 32, spki.length);
        String pubB64 = Base64.getEncoder().encodeToString(rawPub);

        Instant now = Instant.now();
        SignedLicenseLease validLease = signPayload(
            kp.getPrivate(),
            String.format(
                "{\"lease_id\":\"1\",\"hwid\":\"hwid_pos_01\",\"expires_at\":\"%s\",\"grace_period_days\":7}",
                now.plus(30, ChronoUnit.DAYS)
            )
        );

        VerifyResult ok = TertautOfflineVerifier.verifyOffline(
            validLease, pubB64, "hwid_pos_01", null, now
        );
        assertTrue(ok.valid() && !ok.inGracePeriod(), "Valid lease should verify");

        VerifyResult wrongHwid = TertautOfflineVerifier.verifyOffline(
            validLease, pubB64, "hwid_other", null, now
        );
        assertTrue(!wrongHwid.valid() && "HWID_MISMATCH".equals(wrongHwid.reason()), "Wrong HWID should fail");

        SignedLicenseLease tampered = new SignedLicenseLease(
            "json",
            validLease.payloadB64(),
            Base64.getEncoder().encodeToString(new byte[64])
        );
        VerifyResult badSig = TertautOfflineVerifier.verifyOffline(
            tampered, pubB64, "hwid_pos_01", null, now
        );
        assertTrue(!badSig.valid() && "INVALID_SIGNATURE".equals(badSig.reason()), "Tampered signature should fail");

        SignedLicenseLease graceLease = signPayload(
            kp.getPrivate(),
            String.format(
                "{\"lease_id\":\"2\",\"hwid\":null,\"expires_at\":\"%s\",\"grace_period_days\":7}",
                now.minus(2, ChronoUnit.DAYS)
            )
        );
        VerifyResult inGrace = TertautOfflineVerifier.verifyOffline(
            graceLease, pubB64, null, null, now
        );
        assertTrue(inGrace.valid() && inGrace.inGracePeriod(), "Should allow grace period");

        VerifyResult expired = TertautOfflineVerifier.verifyOffline(
            graceLease, pubB64, null, null, now.plus(10, ChronoUnit.DAYS)
        );
        assertTrue(!expired.valid() && "LEASE_EXPIRED".equals(expired.reason()), "Should reject past hard deadline");

        TertautClient client = new TertautClient("http://localhost:3000", "app_pos", pubB64);
        String fp1 = client.fingerprintDevice("terminal-1");
        String fp2 = client.fingerprintDevice("terminal-1");
        assertTrue(fp1.startsWith("hwid_") && fp1.equals(fp2), "HWID fingerprint should be deterministic");

        System.out.println("ALL 6 JVM SDK TESTS PASSED");
    }

    private static SignedLicenseLease signPayload(PrivateKey priv, String json) throws Exception {
        byte[] payloadBytes = json.getBytes(StandardCharsets.UTF_8);
        Signature sig = Signature.getInstance("Ed25519");
        sig.initSign(priv);
        sig.update(payloadBytes);
        byte[] sigBytes = sig.sign();
        return new SignedLicenseLease(
            "json",
            Base64.getEncoder().encodeToString(payloadBytes),
            Base64.getEncoder().encodeToString(sigBytes)
        );
    }

    private static void assertTrue(boolean cond, String msg) {
        if (!cond) {
            throw new AssertionError(msg);
        }
    }
}
