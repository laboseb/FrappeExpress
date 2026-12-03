; ============================================================================
;  Frappe Express - script d'installation Inno Setup (6.3+ / 7.x)
;  La version est transmise par build_all.cmd (/DAppVersion=x.y.z, lue dans Cargo.toml) ;
;  depuis l'editeur Inno Setup, elle est lue dans target\release\FrappeExpress.exe.
; ============================================================================
#ifndef AppVersion
  ; Compilation depuis l'editeur Inno Setup : version lue dans l'executable compile
  #define AppVersion GetStringFileInfo(AddBackslash(SourcePath) + "target\release\FrappeExpress.exe", "ProductVersion")
  #if AppVersion == ""
    #define AppVersion "0.0.0"
  #endif
#endif

[Setup]
AppId={{8F3C2A71-5B4E-4C1D-9E7A-2F6B0D4C9A13}
AppName=Frappe Express
AppVersion={#AppVersion}
AppVerName=Frappe Express {#AppVersion}
AppPublisher=S.BAILLEUL
AppCopyright=© Nov. 2026 S.BAILLEUL - Distribué sous licence GNU GPL v3 ou ultérieure
AppComments=Insertion de textes prédéfinis au curseur, dans toutes les applications
VersionInfoVersion={#AppVersion}
VersionInfoDescription=Installation de Frappe Express
DefaultDirName={autopf}\Frappe Express
DefaultGroupName=Frappe Express
DisableProgramGroupPage=yes
DisableWelcomePage=no
; Installation par défaut pour l'utilisateur courant (sans droits admin) ;
; choix « pour tous les utilisateurs » proposé (ou /ALLUSERS en ligne de commande).
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog commandline
OutputDir=dist
OutputBaseFilename=FrappeExpress-Setup-{#AppVersion}
SetupIconFile=res\app_icon.ico
UninstallDisplayIcon={app}\FrappeExpress.exe
; 2.2.2 : demande à l'Explorateur de rafraîchir ses icônes (sinon l'ancien logo peut rester en cache)
ChangesAssociations=yes
UninstallDisplayName=Frappe Express {#AppVersion}
WizardStyle=modern
WizardImageFile=res\wizard_100.bmp,res\wizard_150.bmp,res\wizard_200.bmp
WizardSmallImageFile=res\wizsmall_100.bmp,res\wizsmall_150.bmp,res\wizsmall_200.bmp
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=no

[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "autostart"; Description: "Démarrer Frappe Express avec Windows (résident dans la zone de notification)"; GroupDescription: "Options :"
Name: "desktopicon"; Description: "Créer une icône sur le Bureau"; GroupDescription: "Options :"; Flags: unchecked

[Files]
Source: "target\release\FrappeExpress.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "HISTORIQUE.md"; DestDir: "{app}"; Flags: ignoreversion
; Image du splash screen (extraite temporairement, non installée)
Source: "res\splash.bmp"; Flags: dontcopy

[Icons]
Name: "{group}\Frappe Express"; Filename: "{app}\FrappeExpress.exe"
Name: "{group}\Aide de Frappe Express"; Filename: "{app}\FrappeExpress.exe"; Parameters: "/aide"; IconFilename: "{sys}\shell32.dll"; IconIndex: 23
Name: "{autodesktop}\Frappe Express"; Filename: "{app}\FrappeExpress.exe"; Tasks: desktopicon

[Registry]
; Démarrage automatique : HKLM (tous les utilisateurs) en mode admin, HKCU sinon
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "FrappeExpress"; ValueData: """{app}\FrappeExpress.exe"" /tray"; Flags: uninsdeletevalue; Tasks: autostart
; Nettoyage à la désinstallation de l'entrée posée par l'application elle-même
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "FrappeExpress"; Flags: uninsdeletevalue

[Run]
; 2.2.2 : vide le cache d'icônes de l'utilisateur (barre des tâches, menu Démarrer)
Filename: "{sys}\ie4uinit.exe"; Parameters: "-show"; Flags: runhidden waituntilterminated skipifdoesntexist runasoriginaluser
Filename: "{app}\FrappeExpress.exe"; Description: "Lancer Frappe Express maintenant"; Flags: nowait postinstall skipifsilent

[Messages]
fr.WelcomeLabel2=Cet assistant va installer [name/ver] sur votre ordinateur.%n%nFrappe Express insère vos textes prédéfinis à l'endroit du curseur, dans toutes les applications, par abréviation (ex. ;bjr) ou par le raccourci Ctrl+Alt+Espace.%n%nVos textes personnels sont conservés lors d'une mise à jour.

[Code]
procedure StopRunningInstances();
var
  ResultCode: Integer;
begin
  { Fermeture propre, puis forcée si nécessaire }
  Exec(ExpandConstant('{app}\FrappeExpress.exe'), '/quitter', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Sleep(500);
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM FrappeExpress.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

{ ---------------------------------------------------------------------------
  Splash screen : affiché ~2,5 s au lancement du setup (sauf mode silencieux)
  --------------------------------------------------------------------------- }
procedure ShowSplash();
var
  Splash: TSetupForm;
  Img: TBitmapImage;
  Info: TNewStaticText;
  W, H, I: Integer;
begin
  try
    ExtractTemporaryFile('splash.bmp');
    W := 520;
    H := 300;
#if Ver >= EncodeVer(6, 6, 0)
    Splash := CreateCustomForm(W, H + 26, True, True);
#else
    Splash := CreateCustomForm();
    Splash.ClientWidth := W;
    Splash.ClientHeight := H + 26;
#endif
    try
      Splash.BorderStyle := bsNone;
      Splash.Position := poScreenCenter;
      Splash.Color := clWhite;
      Img := TBitmapImage.Create(Splash);
      Img.Parent := Splash;
      Img.Left := 0;
      Img.Top := 0;
      Img.Width := W;
      Img.Height := H;
      Img.Stretch := True;
      Img.Bitmap.LoadFromFile(ExpandConstant('{tmp}\splash.bmp'));
      Info := TNewStaticText.Create(Splash);
      Info.Parent := Splash;
      Info.Left := 14;
      Info.Top := H + 6;
      Info.Caption := 'Version {#AppVersion}  -  préparation de l''installation...';
      Splash.Show;
      { rafraîchissements successifs : garantit l'affichage pendant l'attente }
      for I := 1 to 25 do
      begin
        Splash.Repaint;
        Sleep(100);
      end;
    finally
      Splash.Free;
    end;
  except
    { le splash est cosmétique : aucune erreur ne doit bloquer l'installation }
  end;
end;

function InitializeSetup(): Boolean;
begin
  if not WizardSilent() then
    ShowSplash();
  Result := True;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopRunningInstances();
  Result := '';
end;

function InitializeUninstall(): Boolean;
begin
  StopRunningInstances();
  Result := True;
end;
