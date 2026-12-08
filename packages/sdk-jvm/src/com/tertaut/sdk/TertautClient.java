package com.tertaut.sdk;

import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.time.Duration;
import java.time.Instant;
import java.util.HexFormat;

/**
 * Lightweight JVM/Android client for Tertaut Software Licensing (activation + offline Ed25519 verification).
 */
public final class TertautClient {

    private final String serverUrl;
    private final String productId;
    private final String publicKeyB64;
    private final HttpClient http;

    public TertautClient(String serverUrl, String productId, String publicKeyB64) {
        this.serverUrl = serverUrl.replaceAll("/+$", "");
        this.productId = productId;
        this.publicKeyB64 = publicKeyB64;
        this.http = HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(10)).build();
    }

    public String fingerprintDevice() {
        String osName = System.getProperty("os.name", "unknown").toLowerCase();
        String machineId = "";
        if (osName.contains("linux")) {
            for (String path : new String[]{"/etc/machine-id", "/var/lib/dbus/machine-id"}) {
                try {
                    java.nio.file.Path p = java.nio.file.Path.of(path);
                    if (java.nio.file.Files.exists(p)) {
                        machineId = java.nio.file.Files.readString(p).trim();
                        break;
                    }
                } catch (Exception ignored) {
                }
            }
        } else if (osName.contains("mac")) {
            try {
                Process p = new ProcessBuilder("ioreg", "-rd1", "-c", "IOPlatformExpertDevice").start();
                String out = new String(p.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
                for (String line : out.split("\n")) {
                    if (line.contains("IOPlatformUUID") && line.contains("\"")) {
                        String[] parts = line.split("\"");
                        if (parts.length >= 4) {
                            machineId = parts[3].trim();
                            break;
                        }
                    }
                }
            } catch (Exception ignored) {
            }
        } else if (osName.contains("win")) {
            try {
                Process p = new ProcessBuilder(
                    "reg", "query", "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Cryptography", "/v", "MachineGuid"
                ).start();
                String out = new String(p.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
                for (String line : out.split("\n")) {
                    if (line.contains("MachineGuid")) {
                        String[] parts = line.trim().split("\\s+");
                        if (parts.length > 0) {
                            machineId = parts[parts.length - 1].trim();
                            break;
                        }
                    }
                }
            } catch (Exception ignored) {
            }
        }
        return fingerprintDevice(machineId);
    }

    public String fingerprintDevice(String deviceSeed) {
        try {
            String osName = System.getProperty("os.name", "unknown").toLowerCase();
            String osFamily = osName.contains("win") ? "windows" : (osName.contains("mac") ? "macos" : (osName.contains("linux") ? "linux" : osName));
            String raw = String.join(
                "|",
                productId.trim(),
                osFamily,
                deviceSeed != null ? deviceSeed.trim() : ""
            );
            byte[] hash = MessageDigest.getInstance("SHA-256").digest(raw.getBytes(StandardCharsets.UTF_8));
            return "hwid_" + HexFormat.of().formatHex(hash, 0, 16);
        } catch (Exception e) {
            throw new IllegalStateException("SHA-256 unavailable", e);
        }
    }

    public TertautOfflineVerifier.VerifyResult verifyOffline(
        TertautOfflineVerifier.SignedLicenseLease lease,
        String currentHwid,
        String currentDomain
    ) {
        return TertautOfflineVerifier.verifyOffline(
            lease,
            publicKeyB64,
            currentHwid,
            currentDomain,
            Instant.now()
        );
    }

    public String activateRaw(String licenseKey, String hwidHash, String deviceName) throws Exception {
        String body = String.format(
            "{\"licenseKey\":\"%s\",\"hwidHash\":\"%s\",\"deviceName\":\"%s\",\"format\":\"json\"}",
            escapeJson(licenseKey),
            escapeJson(hwidHash != null ? hwidHash : fingerprintDevice()),
            escapeJson(deviceName != null ? deviceName : "JVM-POS")
        );
        HttpRequest req = HttpRequest.newBuilder()
            .uri(URI.create(serverUrl + "/v1/licenses/activate"))
            .header("Content-Type", "application/json")
            .POST(HttpRequest.BodyPublishers.ofString(body))
            .build();

        HttpResponse<String> resp = http.send(req, HttpResponse.BodyHandlers.ofString());
        if (resp.statusCode() < 200 || resp.statusCode() >= 300) {
            throw new RuntimeException("Tertaut activation failed (" + resp.statusCode() + "): " + resp.body());
        }
        return resp.body();
    }

    private static String escapeJson(String s) {
        return s.replace("\\", "\\\\").replace("\"", "\\\"");
    }
}
