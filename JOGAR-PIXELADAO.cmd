@echo off
rem Pixeladão: abre o launcher (Pixeladao.ps1), que acha o jogo sozinho, confere os arquivos e abre o motor.
rem Para escolher o jogo de novo: JOGAR-PIXELADAO.cmd -Escolher
powershell -NoProfile -STA -ExecutionPolicy Bypass -File "%~dp0Pixeladao.ps1" %*
echo.
pause
