using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.Marshalling;

namespace Baam.CompressedToken;


internal unsafe partial class BaamCompressedTokenInterop
{

    [CustomMarshaller(typeof(EnvironmentInfo[]), MarshalMode.ManagedToUnmanagedIn, typeof(ManagedToUnmanagedIn))]
    internal static unsafe class EnvironmentInfosMarshaler
    {
        [StructLayout(LayoutKind.Sequential)]
        internal struct EnvironmentInfoUnmanaged
        {
            public byte* key_id;
            public byte* issuer;
            public byte* audience;
        }
        
        [StructLayout(LayoutKind.Sequential)]
        internal struct EnvironmentInfosUnmanaged
        {
            public EnvironmentInfoUnmanaged* begin;
            public uint count;
        }

        public ref struct ManagedToUnmanagedIn
        {
            public static int BufferSize => sizeof(EnvironmentInfosUnmanaged) + 0x100;

            private EnvironmentInfosUnmanaged* _unmanagedValue;
            private int _elementCount;
            private bool _allocatedEnvs;
            
            public void FromManaged(EnvironmentInfo[] managed, Span<byte> buffer)
            {
                _allocatedEnvs = false;
                _elementCount = managed.Length;
                
                var infosSpan = MemoryMarshal.Cast<byte, EnvironmentInfosUnmanaged>(buffer);
                var infosPtr = (EnvironmentInfosUnmanaged*)Unsafe.AsPointer(ref MemoryMarshal.GetReference(infosSpan));
                var elementsSpan = MemoryMarshal.Cast<EnvironmentInfosUnmanaged, EnvironmentInfoUnmanaged>(infosSpan[1..]);
                if (elementsSpan.Length < managed.Length)
                {
                    _allocatedEnvs = true;
                    elementsSpan = new Span<EnvironmentInfoUnmanaged>(NativeMemory.Alloc((nuint)managed.Length, (nuint)sizeof(EnvironmentInfoUnmanaged)), managed.Length);                    
                }

                for (var i = 0; i < managed.Length; i++)
                {
                    elementsSpan[i] = new()
                    {
                        key_id = Utf8StringMarshaller.ConvertToUnmanaged(managed[i].KeyId),
                        issuer = Utf8StringMarshaller.ConvertToUnmanaged(managed[i].Issuer),
                        audience = Utf8StringMarshaller.ConvertToUnmanaged(managed[i].Audience),
                    };
                }
                
                *infosPtr = new EnvironmentInfosUnmanaged()
                {
                    begin = (EnvironmentInfoUnmanaged*)Unsafe.AsPointer(ref MemoryMarshal.GetReference(elementsSpan)),
                    count = (uint)managed.Length,
                };
                
                _unmanagedValue = infosPtr;
            }

            public EnvironmentInfosUnmanaged* ToUnmanaged()
                => _unmanagedValue;
            public void Free()
            {
                var elementsSpan = new Span<EnvironmentInfoUnmanaged>(_unmanagedValue->begin, _elementCount);
                
                for (var i = 0; i < _elementCount; i++)
                {
                    Utf8StringMarshaller.Free(elementsSpan[i].key_id);
                    Utf8StringMarshaller.Free(elementsSpan[i].issuer);
                    Utf8StringMarshaller.Free(elementsSpan[i].audience);
                }

                if (_allocatedEnvs)
                {
                    NativeMemory.Free(_unmanagedValue->begin);
                }
            }
        }
    }

    [CustomMarshaller(typeof(string), MarshalMode.ManagedToUnmanagedOut, typeof(StringMarshaler))]
    internal static class StringMarshaler
    {
        public static string? ConvertToManaged(byte* ptr)
        {
            if (ptr == null)
                return null;
            
            var result = Marshal.PtrToStringUTF8((IntPtr)ptr);
            // free the returned string right away
            FreeString(ptr);
            return result;
        }
    }

    [LibraryImport("baam_compressed_token", EntryPoint = "bct_create_context")]
    internal static partial void CreateContext(
        [MarshalUsing(typeof(EnvironmentInfosMarshaler))] EnvironmentInfo[] environments,
        [MarshalUsing(typeof(StringMarshaler))] out string? error,
        out IntPtr context
    );
    
    [LibraryImport("baam_compressed_token", EntryPoint = "bct_free_context")]
    internal static partial void FreeContext(IntPtr context);
    
    [LibraryImport("baam_compressed_token", EntryPoint = "bct_compress_jwt", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial void CompressJwt(
        IntPtr context,
        string jwt,
        [MarshalUsing(typeof(StringMarshaler))] out string? error,
        [MarshalUsing(typeof(StringMarshaler))] out string? output
    );
    
    [LibraryImport("baam_compressed_token", EntryPoint = "bct_decompress_jwt", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial void DecompressJwt(
        IntPtr context,
        string compressed,
        [MarshalUsing(typeof(StringMarshaler))] out string? error,
        [MarshalUsing(typeof(StringMarshaler))] out string? output
    );
    
    [LibraryImport("baam_compressed_token", EntryPoint = "bct_free_string")]
    private static partial void FreeString(byte* @string);
}