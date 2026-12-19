# Управление громкостью Windows (Core Audio). Использование:
#   volume.ps1 -Level 50      установить громкость в процентах
#   volume.ps1 -Mute          выключить звук
#   volume.ps1 -Unmute        включить звук
param(
    [int]$Level = -1,
    [switch]$Mute,
    [switch]$Unmute
)

Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;

[Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IAudioEndpointVolume {
    int f(); int g(); int h(); int i();
    int SetMasterVolumeLevelScalar(float fLevel, System.Guid pguidEventContext);
    int j();
    int GetMasterVolumeLevelScalar(out float pfLevel);
    int k(); int l(); int m(); int n();
    int SetMute([MarshalAs(UnmanagedType.Bool)] bool bMute, System.Guid pguidEventContext);
    int GetMute(out bool pbMute);
}

[Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDevice {
    int Activate(ref System.Guid id, int clsCtx, int activationParams, out IAudioEndpointVolume aev);
}

[Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDeviceEnumerator {
    int f();
    int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice endpoint);
}

[ComImport, Guid("BCDE0395-E52F-46C0-AA9C-8A8AA32D3E8F")]
class MMDeviceEnumeratorComObject { }

public class Mur4ikAudio {
    static IAudioEndpointVolume Vol() {
        var enumerator = new MMDeviceEnumeratorComObject() as IMMDeviceEnumerator;
        IMMDevice dev = null;
        Marshal.ThrowExceptionForHR(enumerator.GetDefaultAudioEndpoint(0, 1, out dev));
        IAudioEndpointVolume epv = null;
        var epvid = typeof(IAudioEndpointVolume).GUID;
        Marshal.ThrowExceptionForHR(dev.Activate(ref epvid, 23, 0, out epv));
        return epv;
    }
    public static void SetVolume(float v) {
        Marshal.ThrowExceptionForHR(Vol().SetMasterVolumeLevelScalar(v, System.Guid.Empty));
    }
    public static void SetMute(bool m) {
        Marshal.ThrowExceptionForHR(Vol().SetMute(m, System.Guid.Empty));
    }
}
'@

if ($Mute)   { [Mur4ikAudio]::SetMute($true) }
if ($Unmute) { [Mur4ikAudio]::SetMute($false) }
if ($Level -ge 0) {
    if ($Level -gt 100) { $Level = 100 }
    [Mur4ikAudio]::SetMute($false)
    [Mur4ikAudio]::SetVolume([float]($Level / 100.0))
}
