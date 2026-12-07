using System.Runtime.InteropServices;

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
}
