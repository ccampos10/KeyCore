@echo off

cargo build -r

"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\\x86\signtool.exe" sign ^
 /f certs\mi_certificado.pfx ^
 /p 1234 ^
 /fd sha256 ^
 /tr http://timestamp.digicert.com ^
 /td sha256 ^
 target\release\keyboard_custom_driver.exe

echo Firma terminada.

target\release\keyboard_custom_driver.exe