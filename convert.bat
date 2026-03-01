@echo off
echo ========================================
echo    3MF to STL Converter
echo ========================================
echo.

if "%~1"=="" (
    echo Drag a .3mf file onto this bat file, or type the filename below:
    echo.
    set /p INPUT="Enter .3mf filename: "
) else (
    set "INPUT=%~1"
)

if not exist "%INPUT%" (
    echo.
    echo ERROR: File not found: %INPUT%
    echo Make sure the .3mf file is in the same folder.
    pause
    exit /b 1
)

echo.
echo Converting: %INPUT%
echo.

"%~dp0threemf2stl.exe" "%INPUT%"

if %ERRORLEVEL%==0 (
    echo.
    echo Done! Your .stl file has been created.
) else (
    echo.
    echo Something went wrong. Check the error above.
)

echo.
pause
