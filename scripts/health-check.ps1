# ==============================================================================
# THZ-LANG Health Check -- Diagnostico de ambiente (Windows)
# Verifica: Java 25, GraalVM, LLVM/Clang, MinGW/GCC, Node, Gradle
# Uso: .\scripts\health-check.ps1 [-Fix]
# ==============================================================================

[CmdletBinding()]
param([switch]$Fix)

$ErrorActionPreference = "Continue"
$Raiz = Resolve-Path "$PSScriptRoot\.."

function Test-Cmd($name, $desc, $candidates) {
    $found = Get-Command $name -ErrorAction SilentlyContinue
    if ($found) { Write-Host "[OK] $desc : $($found.Source)" -ForegroundColor Green; return $true }
    foreach ($c in $candidates) {
        $p = Get-Item $c -ErrorAction SilentlyContinue
        if ($p) {
            Write-Host "[OK] $desc : $($p.FullName) (via fallback)" -ForegroundColor Green
            $dir = $p.DirectoryName
            if ($env:PATH -notmatch [regex]::Escape($dir)) {
                $env:PATH = "$dir;$env:PATH"
            }
            return $true
        }
    }
    Write-Host "[FALTA] $desc ($name) nao encontrado" -ForegroundColor Red
    return $false
}

Write-Host "=================================================" -ForegroundColor Cyan
Write-Host " THZ-LANG -- Health Check" -ForegroundColor Cyan
Write-Host "=================================================" -ForegroundColor Cyan

$ok = $true

# Java 25 / GraalVM
$javaCandidates = @(
    "$env:USERPROFILE\scoop\apps\graalvm25-jdk\current\bin\java.exe",
    "$env:ProgramFiles\Java\jdk-25\bin\java.exe"
)
$javaOk = Test-Cmd "java" "Java (JDK 25)" $javaCandidates
if ($javaOk) {
    $javaCmd = Get-Command java -ErrorAction SilentlyContinue
    if ($javaCmd) {
        $javaBin = $javaCmd.Source
        if (-not $env:JAVA_HOME) {
            $env:JAVA_HOME = (Get-Item $javaBin).Directory.Parent.FullName
        }
        & java -version 2>&1 | Select-Object -First 1 | ForEach-Object { Write-Host "      $_" -ForegroundColor DarkGray }
    }
} else {
    $ok = $false
}

# GraalVM Native Image
$graalCandidates = @(
    "$env:USERPROFILE\scoop\apps\graalvm25-jdk\current"
)
$graal = $env:GRAALVM_HOME
if (-not $graal -or -not (Test-Path "$graal\bin\native-image.cmd")) {
    $graal = $graalCandidates | Where-Object { Test-Path "$_\bin\native-image.cmd" } | Select-Object -First 1
}
if ($graal) {
    $env:GRAALVM_HOME = $graal
    if (-not $env:JAVA_HOME) { $env:JAVA_HOME = $graal }
    Write-Host "[OK] GraalVM : $graal" -ForegroundColor Green
} else {
    Write-Host "[AVISO] GraalVM native-image nao encontrado (opcional, so para thz.exe nativo)" -ForegroundColor Yellow
}

# LLVM/Clang
if (-not (Test-Cmd "clang" "LLVM Clang" @("$env:USERPROFILE\scoop\apps\llvm\current\bin\clang.exe"))) { Write-Host "      Scoop: scoop install llvm" -ForegroundColor DarkYellow }

# GCC/MinGW
if (-not (Test-Cmd "gcc" "MinGW GCC" @("$env:USERPROFILE\scoop\apps\mingw\current\bin\gcc.exe"))) { Write-Host "      Scoop: scoop install mingw" -ForegroundColor DarkYellow }

# Node
if (-not (Test-Cmd "node" "Node.js" @())) { $ok = $false } else { & node -v | ForEach-Object { Write-Host "      $_" -ForegroundColor DarkGray } }

# Gradle wrapper
if (Test-Path "$Raiz\gradlew.bat") { Write-Host "[OK] Gradle Wrapper : $Raiz\gradlew.bat" -ForegroundColor Green } else { Write-Host "[FALTA] gradlew.bat" -ForegroundColor Red; $ok = $false }

# Docker / Podman Containers
$podmanCmd = Get-Command "podman" -ErrorAction SilentlyContinue
$dockerCmd = Get-Command "docker" -ErrorAction SilentlyContinue
if ($podmanCmd) {
    Write-Host "[OK] Podman Container Runtime : $($podmanCmd.Source)" -ForegroundColor Green
} elseif ($dockerCmd) {
    Write-Host "[OK] Docker Container Runtime : $($dockerCmd.Source)" -ForegroundColor Green
} else {
    Write-Host "[INFO] Docker / Podman nao encontrados (opcional, para conteineres/devcontainer)" -ForegroundColor DarkGray
}

# Estrutura de Módulos (Monorepo)
$modulosEsperados = @(
    @{ Nome = "thz-core-jvm";   Sibling = "jvm\thz-core-jvm";         Local = "JVM\thz-core-jvm" },
    @{ Nome = "thz-cli-jvm";    Sibling = "jvm\thz-cli-jvm";          Local = "JVM\thz-cli-jvm" },
    @{ Nome = "thz-api-jvm";    Sibling = "jvm\thz-api-jvm";          Local = "JVM\thz-api-jvm" },
    @{ Nome = "thz-agent-jvm";  Sibling = "jvm\thz-agent-jvm";        Local = "JVM\thz-agent-jvm" },
    @{ Nome = "thz-lsp-jvm";    Sibling = "jvm\thz-lsp-jvm";          Local = "JVM\thz-lsp-jvm" },
    @{ Nome = "thz-bench-jvm";  Sibling = "jvm\thz-bench-jvm";        Local = "JVM\thz-bench-jvm" },
    @{ Nome = "thz-lang-cobol"; Sibling = "jvm\thz-lang-cobol";       Local = "JVM\thz-lang-cobol" },
    @{ Nome = "thz-compiler";   Sibling = "compiler";                 Local = "compilador" },
    @{ Nome = "thz-runtime-rs"; Sibling = "crates\thz-runtime-rs";    Local = "src\runtime_rs" },
    @{ Nome = "thz-vscode";     Sibling = "extensions\thz-vscode";    Local = "Extensions\thz-lsp-vscode" },
    @{ Nome = "exemplos";       Sibling = "exemplos";                 Local = "exemplos" }
)
foreach ($m in $modulosEsperados) {
    if ((Test-Path "$Raiz\$($m.Sibling)") -or (Test-Path "$Raiz\$($m.Local)")) {
        Write-Host "[OK] $($m.Nome)" -ForegroundColor Green
    } else {
        Write-Host "[FALTA] $($m.Nome)" -ForegroundColor Red
        $ok = $false
    }
}

Write-Host "=================================================" -ForegroundColor Cyan
if ($ok) { Write-Host " Ambiente OK -- pronto para .\scripts\setup.ps1" -ForegroundColor Green }
else { Write-Host " Corrija os itens [FALTA] acima. Use -Fix para tentar instalar via Scoop." -ForegroundColor Yellow }
if ($Fix) {
    Write-Host "`n[FIX] Tentando scoop install graalvm25-jdk llvm mingw nodejs..." -ForegroundColor Yellow
    & scoop install graalvm25-jdk llvm mingw nodejs 2>&1 | Out-Null
    Write-Host " Re-execute .\scripts\health-check.ps1" -ForegroundColor Cyan
}
