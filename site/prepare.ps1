param([string]$ReleaseData,[string]$Output='artifacts/public')
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$version=(Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version="([^"]+)"').Matches[0].Groups[1].Value
$prefix="CrabWriter-$version"
$files=[ordered]@{
    windows=@("$prefix-windows-x86_64-setup.exe","Instalador .exe")
    portable=@("$prefix-windows-x86_64.zip","ZIP portátil")
    exe=@("crabwriter.exe","Ejecutable")
    wdown=@("CrabWriter-descargador.exe","Descargador")
    linux=@("$prefix-linux-x86_64.deb","Instalador .deb")
    lzip=@("$prefix-linux-x86_64.zip","ZIP portátil")
    ldown=@("$prefix-linux-x86_64-descargador.tar.gz","Descargador")
    mac=@("$prefix-macos-universal.pkg","Instalador .pkg")
    dmg=@("$prefix-macos-universal.dmg","Imagen .dmg")
    mdown=@("$prefix-macos-universal-descargador.zip","Descargador")
    sha=@("SHA256SUMS.txt","Lista de huellas SHA-256")
}
$base="https://github.com/MHAlberto/crabwriter/releases/download/v$version"
$page=[IO.File]::ReadAllText((Join-Path $PSScriptRoot 'index.html')).Replace('{{version}}',$version)
if($ReleaseData){
    $release=Get-Content -LiteralPath $ReleaseData -Encoding UTF8 -Raw | ConvertFrom-Json
    if($release.tag_name -ne "v$version" -or $release.draft){throw 'Versión publicada incorrecta'}
}
foreach($key in $files.Keys){
    $name,$text=$files[$key]
    $size=''
    if($ReleaseData){
        $asset=$release.assets | Where-Object name -CEQ $name
        if(!$asset -or $asset.size -le 0 -or $asset.browser_download_url -ine "$base/$name"){throw "Falta el paquete $name"}
        if($key -ne 'sha'){
            $mb=([double]$asset.size / 1000000).ToString("0.0",[Globalization.CultureInfo]::InvariantCulture)
            $size=" <small>($mb MB)</small>"
        }
    }
    if(!$page.Contains("{{$key}}")){throw "Falta el enlace de $key en la página"}
    $page=$page.Replace("{{$key}}","<a href='$base/$name'>$text$size</a>")
}
if($page.Contains('{{')){throw 'Faltan datos de la plantilla'}
New-Item -ItemType Directory -Path $Output -Force | Out-Null
[IO.File]::WriteAllText((Join-Path (Resolve-Path $Output).Path 'index.html'),$page,[Text.UTF8Encoding]::new($false))
foreach($file in @('site/style.css','docs/screenshots/exportar-proyecto.png','assets/brand/crabwriter.png','assets/brand/icon.png','assets/fonts/Lora.ttf','assets/fonts/OFL.txt','docs/screenshots/tablero-escenas.png','docs/screenshots/intervalo.png','docs/screenshots/seleccion.png','docs/screenshots/biblioteca.png','docs/screenshots/proyecto.png','docs/screenshots/foco.png','docs/screenshots/ortografia-noche.png','docs/screenshots/analisis.png','docs/screenshots/estadisticas.png','docs/screenshots/calendario.png','docs/screenshots/apariencia-noche.png','docs/screenshots/actualizar.png','docs/screenshots/notas.png','docs/screenshots/plan.png','docs/screenshots/revision-comparada.png')){
    Copy-Item -LiteralPath (Join-Path $root $file) -Destination $Output -Force
}
foreach($match in [regex]::Matches($page,'(?:src|href)="([a-z0-9-]+\.(?:png|css|ttf))"')){
    $asset=$match.Groups[1].Value
    if(!(Test-Path -LiteralPath (Join-Path $Output $asset) -PathType Leaf)){throw "Falta el recurso $asset"}
}
