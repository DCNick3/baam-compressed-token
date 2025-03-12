using System.Runtime.InteropServices;

namespace Baam.CompressedToken;


public class BaamTokenCompressor : SafeHandle 
{
    private delegate void OperationDelegate<T>(out string? error, out T output);

    private static T WrapFunction<T>(OperationDelegate<T> operation)
    {
        operation(out var error, out var output);
        if (error != null)
            throw new BaamCompressedTokenException(error);
        return output;
    }
    
    public BaamTokenCompressor(EnvironmentInfo[] environments) : base(IntPtr.Zero, true)
    {
        var context = WrapFunction((out string? error, out IntPtr output) =>
        {
            BaamCompressedTokenInterop.CreateContext(environments, out error, out output);                    
        });
        
        SetHandle(context);
    }

    protected override bool ReleaseHandle()
    {
        BaamCompressedTokenInterop.FreeContext(handle);

        return true;
    }

    public override bool IsInvalid => handle == IntPtr.Zero;

    public string CompressJwt(string jwt) => WrapFunction((out string? error, out string? output) =>
    {
        BaamCompressedTokenInterop.CompressJwt(handle, jwt, out error, out output);
    })!;
    public string DecompressJwt(string compressed) => WrapFunction((out string? error, out string? output) =>
    {
        BaamCompressedTokenInterop.DecompressJwt(handle, compressed, out error, out output);
    })!;
}
    

public class BaamCompressedTokenException(string message) : Exception(message);

public struct EnvironmentInfo
{
    public string KeyId;
    public string Issuer;
    public string Audience;
}