; Instalador de CICADA para Windows (Inno Setup 6.7 o posterior).
;
; Se genera con `installer\build.ps1`, que compila y pasa la versión:
;   ISCC /DAppVersion=0.2.0 installer\cicada.iss  →  dist\cicada-setup-0.2.0.exe
;
; Instala para el usuario actual, sin pedir permisos de administrador, en la
; misma carpeta que usaba el instalador anterior: una versión nueva se instala
; encima y conserva todo. Studio lo descarga y lo lanza solo para
; actualizarse, con `/SILENT /CLOSEAPPLICATIONS /update=1`: entonces cierra
; Studio si sigue abierto, no pregunta nada y vuelve a abrir Studio al
; terminar.

#if Ver < EncodeVer(6, 7, 0)
  #error Hace falta Inno Setup 6.7 o posterior: winget upgrade JRSoftware.InnoSetup
#endif
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#define Root ".."
; El perfil de Cargo de los ejecutables: `dist` para publicar, `release`
; para instalar rápido desde el código.
#ifndef Profile
  #define Profile "dist"
#endif
#define Repo "https://github.com/miguelacaceresrios/cicada"

[Setup]
; No cambiar nunca: es lo que reconoce una instalación anterior.
AppId={{6A1C0F2E-9B4D-4C7A-8E3F-C1CADA5D10A1}
AppName=CICADA
AppVersion={#AppVersion}
AppVerName=CICADA {#AppVersion}
AppPublisher=CICADA
AppPublisherURL={#Repo}
AppSupportURL={#Repo}/issues
AppUpdatesURL={#Repo}/releases
VersionInfoVersion={#AppVersion}
VersionInfoDescription=Instalador de CICADA
DefaultDirName={localappdata}\Programs\CICADA
; Una sola ventana: qué es CICADA, las opciones e Instalar. Sin bienvenida,
; sin preguntar la carpeta (siempre la tuya de programas) y sin resumen.
DisableWelcomePage=yes
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
UsePreviousTasks=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#Root}\dist
OutputBaseFilename=cicada-setup-{#AppVersion}
SetupIconFile={#Root}\crates\cicada-studio\assets\icon.ico
UninstallDisplayIcon={app}\cicada-studio.exe
UninstallDisplayName=CICADA
; Oscuro y sin imágenes: texto sobre el mismo fondo que Studio. El resto del
; aspecto está en [Code]. La licencia va con el programa; no hace falta una
; página para aceptarla.
WizardStyle=modern dark hidebevels
WizardBackColor=#14151f
WizardImageFile=
WizardSmallImageFile=
Compression=lzma2/max
SolidCompression=yes
; Si Studio está abierto, se cierra para poder reemplazarlo.
CloseApplications=yes
RestartApplications=no
ChangesEnvironment=yes
ChangesAssociations=yes
ShowLanguageDialog=no

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[Messages]
; Los textos de serie hablan de usted y con mayúsculas en cada palabra; los
; que se ven, de tú y como el resto de CICADA.
es.SetupWindowTitle=Instalar %1
; El botón ya se explica solo.
es.ClickFinish=
es.WizardPreparing=Antes de instalar
es.ApplicationsFound=Hay que cerrar estos programas para instalar. Si es CICADA Studio, lo que no hayas guardado vuelve tal cual al abrirlo.
es.CloseApplications=&Cerrarlos e instalar
es.DontCloseApplications=&No cerrarlos
es.ErrorCloseApplications=No se pudieron cerrar todos. Ciérralos tú antes de seguir.
es.WizardInstalling=Instalando
es.FinishedHeadingLabel=CICADA está instalado
es.FinishedLabel=Lo encuentras en el menú Inicio como CICADA Studio. Las guías de dentro te llevan paso a paso desde la primera pieza.
es.FinishedLabelNoIcons=Las guías de dentro de Studio te llevan paso a paso desde la primera pieza.
es.ExitSetupTitle=Salir
es.ExitSetupMessage=CICADA aún no está instalado. Si sales ahora, no se instala nada.%n%n¿Salir?
es.SetupAlreadyRunning=El instalador ya está abierto.
es.UninstallAppFullTitle=Desinstalar %1
es.ConfirmUninstall=¿Desinstalar %1? Tus piezas de Documentos\CICADA no se tocan.
es.WizardUninstalling=Desinstalando
es.UninstallStatusLabel=Un momento: %1 se está desinstalando.
es.UninstalledAll=%1 está desinstalado. Tus piezas siguen en Documentos\CICADA.
es.UninstalledMost=%1 está desinstalado, pero algunos archivos no se pudieron borrar: puedes borrarlos tú.

[CustomMessages]
; Lo que se lee encima de las opciones, en la única página del instalador.
es.Intro=Música escrita como código: hardcore, gabber y hakken, en WAV y en vídeo con visuales.%n%nSe instala solo para ti, sin permisos de administrador. Tus piezas se guardan en Documentos\CICADA.%n%nVersión {#AppVersion}

[Tasks]
Name: "desktopicon"; Description: "Acceso directo en el Escritorio"
Name: "assoc"; Description: "Abrir los archivos .cicada con doble clic"
Name: "path"; Description: "Usar «cicada» desde la terminal"; Flags: unchecked

[Dirs]
; Donde viven tus piezas. Desinstalar no las toca.
Name: "{userdocs}\CICADA"; Flags: uninsneveruninstall

[Files]
Source: "{#Root}\target\{#Profile}\cicada-studio.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\target\{#Profile}\cicada.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\crates\cicada-studio\assets\icon.ico"; DestDir: "{app}"; DestName: "cicada.ico"; Flags: ignoreversion
Source: "{#Root}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
; Los ejemplos y los audios de las guías, sin pisar los que hayas cambiado.
Source: "{#Root}\examples\*.cicada"; DestDir: "{userdocs}\CICADA\ejemplos"; Flags: recursesubdirs onlyifdoesntexist uninsneveruninstall
Source: "{#Root}\docs\guias\sonidos\*"; DestDir: "{userdocs}\CICADA\guias\sonidos"; Flags: recursesubdirs onlyifdoesntexist uninsneveruninstall

[InstallDelete]
; Lo que dejaba el instalador anterior, que era un script.
Type: files; Name: "{app}\uninstall.ps1"

[Icons]
Name: "{userprograms}\CICADA Studio"; Filename: "{app}\cicada-studio.exe"; WorkingDir: "{userdocs}\CICADA"; Comment: "Música electrónica escrita como código"
Name: "{userdesktop}\CICADA Studio"; Filename: "{app}\cicada-studio.exe"; WorkingDir: "{userdocs}\CICADA"; Comment: "Música electrónica escrita como código"; Tasks: desktopicon

[Registry]
; Abrir las piezas con doble clic.
Root: HKCU; Subkey: "Software\Classes\.cicada"; ValueType: string; ValueName: ""; ValueData: "CICADA.Track"; Flags: uninsdeletevalue; Tasks: assoc
Root: HKCU; Subkey: "Software\Classes\CICADA.Track"; ValueType: string; ValueName: ""; ValueData: "Pieza de CICADA"; Flags: uninsdeletekey; Tasks: assoc
Root: HKCU; Subkey: "Software\Classes\CICADA.Track\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\cicada.ico"""; Tasks: assoc
Root: HKCU; Subkey: "Software\Classes\CICADA.Track\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\cicada-studio.exe"" ""%1"""; Tasks: assoc
; La CLI en el PATH del usuario.
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Check: NeedsAddPath(ExpandConstant('{app}')); Tasks: path
; La entrada que creaba el instalador anterior en Configuración > Aplicaciones:
; ahora la gestiona este, y no debe haber dos.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\CICADA"; ValueType: none; Flags: deletekey

[Run]
Filename: "{app}\cicada-studio.exe"; Description: "Abrir CICADA Studio"; WorkingDir: "{userdocs}\CICADA"; Flags: nowait postinstall skipifsilent
; Una actualización lanzada desde Studio vuelve a abrirlo al terminar.
Filename: "{app}\cicada-studio.exe"; WorkingDir: "{userdocs}\CICADA"; Flags: nowait; Check: IsUpdate

[UninstallDelete]
; Lo que Studio recuerda entre sesiones.
Type: filesandordirs; Name: "{localappdata}\CICADA"

[Code]
function IsUpdate: Boolean;
begin
  Result := ExpandConstant('{param:update|0}') = '1';
end;

{ La carpeta no está ya en el PATH del usuario. }
function NeedsAddPath(Dir: string): Boolean;
var
  Path: string;
begin
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', Path) then
  begin
    Result := True;
    exit;
  end;
  Result := Pos(';' + Uppercase(Dir) + ';', ';' + Uppercase(Path) + ';') = 0;
end;

{ Al desinstalar, la carpeta sale del PATH. }
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Path, Dir: string;
  At: Integer;
begin
  if CurUninstallStep <> usPostUninstall then
    exit;
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', Path) then
    exit;
  Dir := ExpandConstant('{app}');
  At := Pos(';' + Uppercase(Dir), ';' + Uppercase(Path));
  if At = 0 then
    exit;
  { At cuenta sobre el PATH con un «;» delante: en el de verdad, el «;»
    previo está en At - 1, y si era la primera carpeta no lo hay. }
  if At = 1 then
    Delete(Path, 1, Length(Dir))
  else
    Delete(Path, At - 1, Length(Dir) + 1);
  if (Length(Path) > 0) and (Path[1] = ';') then
    Delete(Path, 1, 1);
  RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Path);
end;

{ ── Aspecto ──────────────────────────────────────────────────────────────
  Sin imágenes: cada ventana es texto sobre el fondo de Studio, con un
  título grande y fino, una raya de color debajo y lo demás a partir de ahí,
  siempre con el mismo margen. Los colores son los de Studio, en el orden
  de Pascal ($BBGGRR). }
const
  BackColor = $1F1514;
  { El margen de la izquierda, el mismo que deja Inno a las páginas. }
  Margin = 40;
  TitleColor = $F5CAC0;
  BodyColor = $C4968C;
  AccentColor = $8E76F7;

type
  TThemeOptions = record
    Flags: Cardinal;
    Mask: Cardinal;
  end;

var
  { El título de las páginas de dentro: «CICADA» en las opciones y lo que
    toque en las demás. }
  Heading: TNewStaticText;

function DwmSetWindowAttribute(Wnd: HWND; Attribute: Cardinal; var Value: Cardinal; Size: Cardinal): Integer;
  external 'DwmSetWindowAttribute@dwmapi.dll stdcall delayload';
function SetWindowThemeAttribute(Wnd: HWND; Attribute: Integer; var Options: TThemeOptions; Size: Cardinal): Integer;
  external 'SetWindowThemeAttribute@uxtheme.dll stdcall delayload';

{ La barra de título, del color del fondo (en Windows 11) y sin icono: la
  ventana es una sola superficie. El icono sigue en la barra de tareas. }
procedure Chrome(Wnd: HWND);
var
  Color: Cardinal;
  Options: TThemeOptions;
begin
  { DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR y DWMWA_TEXT_COLOR. }
  Color := BackColor;
  DwmSetWindowAttribute(Wnd, 34, Color, 4);
  DwmSetWindowAttribute(Wnd, 35, Color, 4);
  Color := TitleColor;
  DwmSetWindowAttribute(Wnd, 36, Color, 4);
  { WTA_NONCLIENT: WTNCA_NODRAWICON y WTNCA_NOSYSMENU. }
  Options.Flags := 6;
  Options.Mask := 6;
  SetWindowThemeAttribute(Wnd, 1, Options, 8);
end;

procedure Paint(L: TNewStaticText; Color: Integer);
begin
  L.StyleElements := L.StyleElements - [seFont];
  L.Font.Color := Color;
end;

{ El título y su raya, arriba de `Parent`. Devuelve dónde empieza lo demás. }
function Head(Parent: TWinControl; L: TNewStaticText): Integer;
var
  Line: TPanel;
begin
  L.Parent := Parent;
  L.Font.Name := 'Segoe UI Light';
  L.Font.Size := 28;
  L.Font.Style := [];
  L.WordWrap := False;
  L.AutoSize := False;
  L.SetBounds(ScaleX(Margin), ScaleY(40), Parent.ClientWidth - 2 * ScaleX(Margin), ScaleY(52));
  Paint(L, TitleColor);
  Line := TPanel.Create(Parent);
  Line.Parent := Parent;
  Line.BevelOuter := bvNone;
  Line.ParentBackground := False;
  Line.StyleElements := [];
  Line.Color := AccentColor;
  Line.SetBounds(ScaleX(Margin + 2), L.Top + L.Height + ScaleY(10), ScaleX(36), ScaleY(2));
  Result := L.Top + L.Height + ScaleY(30);
end;

{ Un texto que ocupa todo el ancho desde `Left`, `Top`. }
procedure Body(L: TNewStaticText; Left, Top: Integer);
begin
  L.WordWrap := True;
  L.SetBounds(Left, Top, L.Parent.ClientWidth - 2 * Left, L.Height);
  WizardForm.AdjustLabelHeight(L);
  Paint(L, BodyColor);
end;

procedure InitializeWizard;
var
  Top: Integer;
  Intro: TNewStaticText;
begin
  { Las páginas de dentro: el título propio en lugar de la cabecera. }
  WizardForm.MainPanel.Visible := False;
  Heading := TNewStaticText.Create(WizardForm);
  Top := Head(WizardForm.InnerPage, Heading);
  WizardForm.InnerNotebook.SetBounds(ScaleX(Margin), Top,
    WizardForm.InnerPage.ClientWidth - 2 * ScaleX(Margin), WizardForm.InnerPage.ClientHeight - Top - ScaleY(8));
  { Las opciones llevan delante qué es CICADA. }
  Intro := TNewStaticText.Create(WizardForm);
  Intro.Parent := WizardForm.SelectTasksPage;
  Intro.Caption := CustomMessage('Intro');
  Body(Intro, ScaleX(2), 0);
  WizardForm.SelectTasksLabel.Visible := False;
  WizardForm.TasksList.SetBounds(0, Intro.Top + Intro.Height + ScaleY(20),
    WizardForm.TasksList.Width, WizardForm.SelectTasksPage.ClientHeight - Intro.Height - ScaleY(20));
  { El final. }
  WizardForm.WizardBitmapImage2.Visible := False;
  Top := Head(WizardForm.FinishedPage, WizardForm.FinishedHeadingLabel);
  WizardForm.FinishedLabel.Left := ScaleX(Margin + 2);
  WizardForm.FinishedLabel.Top := Top;
  Chrome(WizardForm.Handle);
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpSelectTasks then
  begin
    Heading.Caption := 'CICADA';
    { Sin la página de «listo», el botón de las opciones ya instala. }
    WizardForm.NextButton.Caption := SetupMessage(msgButtonInstall);
  end
  else
    Heading.Caption := WizardForm.PageNameLabel.Caption;
  if CurPageID = wpFinished then
  begin
    { Sin la frase de «pulsa Finalizar», al texto le sobraban dos líneas. }
    WizardForm.FinishedLabel.Caption := Trim(WizardForm.FinishedLabel.Caption);
    Body(WizardForm.FinishedLabel, WizardForm.FinishedLabel.Left, WizardForm.FinishedLabel.Top);
    WizardForm.RunList.SetBounds(WizardForm.FinishedLabel.Left - ScaleX(2),
      WizardForm.FinishedLabel.Top + WizardForm.FinishedLabel.Height + ScaleY(20),
      WizardForm.FinishedLabel.Width, WizardForm.RunList.Height);
  end;
end;

{ La desinstalación, igual: título, raya y el progreso debajo. }
procedure InitializeUninstallProgressForm;
var
  Top: Integer;
  Title: TNewStaticText;
begin
  UninstallProgressForm.MainPanel.Visible := False;
  Title := TNewStaticText.Create(UninstallProgressForm);
  Title.Caption := SetupMessage(msgWizardUninstalling);
  Top := Head(UninstallProgressForm.InnerPage, Title);
  UninstallProgressForm.InnerNotebook.SetBounds(ScaleX(Margin), Top,
    UninstallProgressForm.InnerPage.ClientWidth - 2 * ScaleX(Margin),
    UninstallProgressForm.InnerPage.ClientHeight - Top - ScaleY(8));
  { Aquí Inno los mete un poco más adentro que en el instalador. }
  UninstallProgressForm.StatusLabel.Left := 0;
  UninstallProgressForm.StatusLabel.Width := UninstallProgressForm.InstallingPage.ClientWidth;
  UninstallProgressForm.ProgressBar.Left := 0;
  UninstallProgressForm.ProgressBar.Width := UninstallProgressForm.InstallingPage.ClientWidth;
  Chrome(UninstallProgressForm.Handle);
end;
