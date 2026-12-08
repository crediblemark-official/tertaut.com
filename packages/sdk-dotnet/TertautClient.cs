using System.Net.Http;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;

namespace Tertaut.Sdk;

public static class TertautClient
{
    private const string LibName = "tertaut_ffi";

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr tertaut_fingerprint_current_device([MarshalAs(UnmanagedType.LPUTF8Str)] string productId);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr tertaut_verify_lease_offline_json(
        [MarshalAs(UnmanagedType.LPUTF8Str)] string signedLeaseJson,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string publicKeyB64,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string? currentHwid,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string? currentDomain
    );

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern void tertaut_free_string(IntPtr ptr);

    private static string ConsumePtr(IntPtr ptr)
    {
        if (ptr == IntPtr.Zero) return string.Empty;
        try
        {
            return Marshal.PtrToStringUTF8(ptr) ?? string.Empty;
        }
        finally
        {
            tertaut_free_string(ptr);
        }
    }

    public static string FingerprintCurrentDevice(string productId) =>
        ConsumePtr(tertaut_fingerprint_current_device(productId));

    public static string VerifyLeaseOfflineJson(
        string signedLeaseJson,
        string publicKeyB64,
        string? currentHwid = null,
        string? currentDomain = null
    ) => ConsumePtr(tertaut_verify_lease_offline_json(signedLeaseJson, publicKeyB64, currentHwid, currentDomain));

    private static readonly HttpClient SharedHttp = new();

    public static async Task<string> ActivateLicenseAsync(
        string baseUrl,
        string licenseKey,
        string hwidHash,
        string deviceName = "Desktop"
    )
    {
        var payload = JsonSerializer.Serialize(new
        {
            licenseKey,
            hwidHash,
            deviceName,
            format = "json"
        });
        using var content = new StringContent(payload, Encoding.UTF8, "application/json");
        var resp = await SharedHttp.PostAsync($"{baseUrl.TrimEnd('/')}/v1/licenses/activate", content);
        var body = await resp.Content.ReadAsStringAsync();
        if (!resp.IsSuccessStatusCode)
            throw new HttpRequestException($"Tertaut activate failed ({(int)resp.StatusCode}): {body}");
        return body;
    }

    public static async Task<string> SyncMeteringAsync(string baseUrl, object batchPayload)
    {
        var payload = JsonSerializer.Serialize(batchPayload);
        using var content = new StringContent(payload, Encoding.UTF8, "application/json");
        var resp = await SharedHttp.PostAsync($"{baseUrl.TrimEnd('/')}/v1/metering/sync", content);
        var body = await resp.Content.ReadAsStringAsync();
        if (!resp.IsSuccessStatusCode)
            throw new HttpRequestException($"Tertaut metering sync failed ({(int)resp.StatusCode}): {body}");
        return body;
    }
}
