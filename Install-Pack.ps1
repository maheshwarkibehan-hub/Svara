#Requires -Version 7.0
param([ValidateSet("Speech","AI")] [string]$Pack="Speech",
      [string]$Destination=(Join-Path $PSScriptRoot 'target\release'))
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
function Test-FileHash($Path,$Expected) {
    if ((Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash -ne $Expected) {
        throw "SHA-256 mismatch for $Path"
    }
}
if ($Pack -eq 'Speech') {
    $archive='https://github.com/ggml-org/whisper.cpp/releases/download/b5130/whisper-bin-x64.zip'
    $zipHash='f9ec6c52a2e949b62ab51fa21d0d497958f9e41c3010c157c4e42932d5316f3c'
    $url='https://huggingface.co/voquill/whisper-hindi2hinglish-apex-ggml/resolve/main/ggml-hindi2hinglish-apex-q5_1.bin'
    $manifest=Get-Content "$PSScriptRoot/assets/whisper.sha256"
    $model='model.bin'
} else {
    $archive='https://github.com/ggml-org/llama.cpp/releases/download/b13418/llama-b13418-bin-win-cpu-x64.zip'
    $zipHash='04e64b1c07fb7ef70a332fcb6ed44accbc444ef56600b3b4046cfdbf870d36b9'
    $url='https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/resolve/main/Qwen3.5-2B-Q4_K_M.gguf'
    $manifest=@(Get-Content "$PSScriptRoot/assets/ai.sha256") + 'aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223 model.gguf'
    $model='model.gguf'
}
$folder=Join-Path $Destination "Svara$Pack"
if(Test-Path -LiteralPath $folder){throw "Already exists. Move the old pack aside first. $folder"}
$stage=Join-Path $Destination ([guid]::NewGuid().ToString())
$ready=New-Item -ItemType Directory -Path "$stage/pack" -Force
Write-Output "Downloading $Pack into $stage"
Invoke-WebRequest -Uri $archive -OutFile "$stage/runtime.zip"
Test-FileHash "$stage/runtime.zip" $zipHash
Expand-Archive -LiteralPath "$stage/runtime.zip" -DestinationPath "$stage/runtime"
foreach ($line in $manifest) {
    $hash,$name=$line.Split(' ',2)
    $target=Join-Path $ready.FullName $name
    if($name -eq $model) {
        Invoke-WebRequest -Uri $url -OutFile $target
    } else {
        $source=Get-ChildItem "$stage/runtime" -Recurse -File -Filter $name | Select-Object -First 1
        Copy-Item -LiteralPath $source.FullName -Destination $target
    }
    Test-FileHash $target $hash
}
Move-Item -LiteralPath $ready.FullName -Destination $folder
Write-Output "Installed $folder. Restart Svara. Download cache is in $stage"
