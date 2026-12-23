; Instalador de Tasaria para Windows. Lo compila herramientas/instalador_windows.sh, que define
; VERSION (x.y.z), EXE, SALIDA e IMAGENES. Instala para la persona actual, sin permisos de administrador.
Unicode true
SetCompressor /SOLID lzma
!include "MUI2.nsh"
!include "FileFunc.nsh"

!define CLAVE "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tasaria"

Name "Tasaria"
BrandingText "Tasaria ${VERSION}"
Caption "Instalar Tasaria ${VERSION}"
OutFile "${SALIDA}"
InstallDir "$LOCALAPPDATA\Programs\Tasaria"
InstallDirRegKey HKCU "Software\Tasaria" "Carpeta"
RequestExecutionLevel user
ManifestDPIAware true

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Tasaria"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "Instalador de Tasaria"
VIAddVersionKey "LegalCopyright" "Licencia Apache 2.0"

!define MUI_ICON "..\tasaria.ico"
!define MUI_UNICON "..\tasaria.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "${IMAGENES}/lateral.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "${IMAGENES}/lateral.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "${IMAGENES}/cabecera.bmp"
!define MUI_HEADERIMAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_HEADERIMAGE_UNBITMAP "${IMAGENES}/cabecera.bmp"
!define MUI_HEADERIMAGE_UNBITMAP_STRETCH AspectFitHeight
!define MUI_ABORTWARNING

!define MUI_WELCOMEPAGE_TITLE "Instalar Tasaria ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "Tasaria calcula las contribuciones de una importación en tu equipo.$\r$\n$\r$\nSe instala solo para ti y no pide permisos de administrador. Las operaciones que ya tengas guardadas no cambian."
!define MUI_FINISHPAGE_TITLE "Tasaria está instalada"
!define MUI_FINISHPAGE_TEXT "La encuentras en el menú Inicio."
!define MUI_FINISHPAGE_RUN "$INSTDIR\Tasaria.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Abrir Tasaria"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "../../LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Spanish"

Section "Tasaria" Principal
    SectionIn RO
    SetOutPath "$INSTDIR"
    File "/oname=Tasaria.exe" "${EXE}"
    File "/oname=LICENSE.txt" "../../LICENSE"
    File "/oname=NOTICE.txt" "../../NOTICE"
    File "/oname=LICENCIAS.txt" "../LICENCIAS.txt"
    WriteUninstaller "$INSTDIR\Desinstalar.exe"
    CreateShortcut "$SMPROGRAMS\Tasaria.lnk" "$INSTDIR\Tasaria.exe"
    WriteRegStr HKCU "Software\Tasaria" "Carpeta" "$INSTDIR"
    WriteRegStr HKCU "${CLAVE}" "DisplayName" "Tasaria"
    WriteRegStr HKCU "${CLAVE}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${CLAVE}" "DisplayIcon" "$INSTDIR\Tasaria.exe"
    WriteRegStr HKCU "${CLAVE}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${CLAVE}" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
    WriteRegStr HKCU "${CLAVE}" "QuietUninstallString" '"$INSTDIR\Desinstalar.exe" /S'
    WriteRegDWORD HKCU "${CLAVE}" "NoModify" 1
    WriteRegDWORD HKCU "${CLAVE}" "NoRepair" 1
    ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
    WriteRegDWORD HKCU "${CLAVE}" "EstimatedSize" $0
SectionEnd

Section /o "Acceso directo en el escritorio" Escritorio
    CreateShortcut "$DESKTOP\Tasaria.lnk" "$INSTDIR\Tasaria.exe"
SectionEnd

LangString D_Principal ${LANG_SPANISH} "El programa y su acceso en el menú Inicio."
LangString D_Escritorio ${LANG_SPANISH} "Agrega Tasaria al escritorio."
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
    !insertmacro MUI_DESCRIPTION_TEXT ${Principal} $(D_Principal)
    !insertmacro MUI_DESCRIPTION_TEXT ${Escritorio} $(D_Escritorio)
!insertmacro MUI_FUNCTION_DESCRIPTION_END

; Solo borra lo que instaló. Las operaciones viven en otra carpeta y se conservan.
Section "Uninstall"
    Delete "$INSTDIR\Tasaria.exe"
    Delete "$INSTDIR\LICENSE.txt"
    Delete "$INSTDIR\NOTICE.txt"
    Delete "$INSTDIR\LICENCIAS.txt"
    Delete "$INSTDIR\Desinstalar.exe"
    RMDir "$INSTDIR"
    Delete "$SMPROGRAMS\Tasaria.lnk"
    Delete "$DESKTOP\Tasaria.lnk"
    DeleteRegKey HKCU "${CLAVE}"
    DeleteRegKey HKCU "Software\Tasaria"
SectionEnd
