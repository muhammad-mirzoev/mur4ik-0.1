# Открывает историю буфера обмена Windows (Win + V)
Add-Type -MemberDefinition '[DllImport("user32.dll")] public static extern void keybd_event(byte bVk, byte bScan, int dwFlags, int dwExtraInfo);' -Name Keys -Namespace Mur4ik
$LWIN = 0x5B; $V = 0x56; $KEYUP = 0x2
[Mur4ik.Keys]::keybd_event($LWIN, 0, 0, 0)
[Mur4ik.Keys]::keybd_event($V, 0, 0, 0)
[Mur4ik.Keys]::keybd_event($V, 0, $KEYUP, 0)
[Mur4ik.Keys]::keybd_event($LWIN, 0, $KEYUP, 0)
