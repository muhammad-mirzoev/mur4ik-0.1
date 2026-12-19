# Переключает раскладку клавиатуры Windows (Win + Пробел)
Add-Type -MemberDefinition '[DllImport("user32.dll")] public static extern void keybd_event(byte bVk, byte bScan, int dwFlags, int dwExtraInfo);' -Name Keys -Namespace Mur4ik
$LWIN = 0x5B; $SPACE = 0x20; $KEYUP = 0x2
[Mur4ik.Keys]::keybd_event($LWIN, 0, 0, 0)
[Mur4ik.Keys]::keybd_event($SPACE, 0, 0, 0)
[Mur4ik.Keys]::keybd_event($SPACE, 0, $KEYUP, 0)
[Mur4ik.Keys]::keybd_event($LWIN, 0, $KEYUP, 0)
