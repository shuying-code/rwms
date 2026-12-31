# ============================================
# RWMS仓库管理系统 - PowerShell 自动化构建脚本
# ============================================

Write-Host "============================================" -ForegroundColor Green # 输出提示信息
Write-Host "RWMS仓库管理系统 - 自动化构建脚本" -ForegroundColor Green # 输出提示信息
Write-Host "============================================" -ForegroundColor Green # 输出提示信息

# 步骤1：检查 Rust 环境
Write-Host "" # 输出提示信息
Write-Host "[STEP 1] 检查 Rust 环境..." -ForegroundColor Cyan # 输出提示信息

try { # 异常捕获块
    $rustcVersion = rustc --version # 变量赋值 $rustcVersion
    Write-Host "[INFO] $rustcVersion" -ForegroundColor Green # 输出提示信息
} catch { # 执行脚本语句
    Write-Host "[ERROR] Rust 环境未安装或未正确配置" -ForegroundColor Red # 输出提示信息
    Write-Host "请先安装 Rust: https://www.rust-lang.org/" -ForegroundColor Yellow # 输出提示信息
    Read-Host "按任意键退出" # 执行脚本语句
    exit 1 # 执行脚本语句
} # 结束代码块

# 步骤2：检查 Inno Setup
Write-Host "" # 输出提示信息
Write-Host "[STEP 2] 检查 Inno Setup 环境..." -ForegroundColor Cyan # 输出提示信息

$isccPaths = @(
    "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    "C:\Program Files\Inno Setup 6\ISCC.exe" # 执行脚本语句
) # 结束代码块

$isccExe = $null # 变量赋值 $isccExe
foreach ($path in $isccPaths) { # 遍历循环
    if (Test-Path $path) { # 条件判断
        $isccExe = $path # 变量赋值 $isccExe
        break # 执行脚本语句
    } # 结束代码块
} # 结束代码块

if ($isccExe) { # 条件判断
    Write-Host "[INFO] 检查到 Inno Setup: $isccExe" -ForegroundColor Green # 输出提示信息
    $buildOnly = $false # 变量赋值 $buildOnly
} else { # 否则分支
    Write-Host "[WARNING] Inno Setup 未安装，将进行普通编译但不打包" -ForegroundColor Yellow # 输出提示信息
    $buildOnly = $true # 变量赋值 $buildOnly
} # 结束代码块

# 步骤3：清理之前的构建
Write-Host "" # 输出提示信息
Write-Host "[STEP 3] 清理之前的构建文件..." -ForegroundColor Cyan # 输出提示信息

if (Test-Path "target\release\rwms.exe") { # 条件判断
    Remove-Item "target\release\rwms.exe" -Force # 删除文件或目录
} # 结束代码块

if (Test-Path "target\release\installer") { # 条件判断
    Remove-Item "target\release\installer" -Recurse -Force # 删除文件或目录
} # 结束代码块

# 确保必要的目录存在
if (!(Test-Path "logs")) { # 条件判断
    New-Item -ItemType Directory -Path "logs" | Out-Null # 创建文件或目录
} # 结束代码块

if (!(Test-Path "database")) { # 条件判断
    New-Item -ItemType Directory -Path "database" | Out-Null # 创建文件或目录
} # 结束代码块

# 步骤4：构建 release 版本
Write-Host "" # 输出提示信息
Write-Host "[STEP 4] 构建 release 版本..." -ForegroundColor Cyan # 输出提示信息

try { # 异常捕获块
    cargo build --release # 执行脚本语句
    if ($LASTEXITCODE -ne 0) { # 条件判断
        throw "编译失败" # 抛出异常
    } # 结束代码块
    Write-Host "[SUCCESS] Release 版本构建成功" -ForegroundColor Green # 输出提示信息
} catch { # 执行脚本语句
    Write-Host "[ERROR] 编译失败！" -ForegroundColor Red # 输出提示信息
    Read-Host "按任意键退出" # 执行脚本语句
    exit 1 # 执行脚本语句
} # 结束代码块

# 检查编译产物
if (!(Test-Path "target\release\rwms.exe")) { # 条件判断
    Write-Host "[ERROR] 编译产物不存在" -ForegroundColor Red # 输出提示信息
    exit 1 # 执行脚本语句
} # 结束代码块

# 步骤5：生成安装程序（如果Inno Setup可用）
if (-not $buildOnly) { # 条件判断
    Write-Host "" # 输出提示信息
    Write-Host "[STEP 5] 生成 Windows 安装程序..." -ForegroundColor Cyan # 输出提示信息
    
    try { # 异常捕获块
        & $isccExe installer.iss # 执行脚本语句
        if ($LASTEXITCODE -ne 0) { # 条件判断
            throw "Inno Setup 编译失败" # 抛出异常
        } # 结束代码块
        Write-Host "[SUCCESS] 安装程序生成成功" -ForegroundColor Green # 输出提示信息
        Write-Host "" # 输出提示信息
        Write-Host "安装程序位置: target\release\installer\rwms-setup-1.0.0.exe" -ForegroundColor Yellow # 输出提示信息
    } catch { # 执行脚本语句
        Write-Host "[ERROR] Inno Setup 编译失败！" -ForegroundColor Red # 输出提示信息
    } # 结束代码块
} else { # 否则分支
    Write-Host "" # 输出提示信息
    Write-Host "可执行文件: target\release\rwms.exe" -ForegroundColor Yellow # 输出提示信息
} # 结束代码块

Write-Host "" # 输出提示信息
Write-Host "============================================" -ForegroundColor Green # 输出提示信息
if (-not $buildOnly) { # 条件判断
    Write-Host "构建完成！安装程序已生成。" -ForegroundColor Green # 输出提示信息
} else { # 否则分支
    Write-Host "构建完成！(未安装 Inno Setup，跳过打包)" -ForegroundColor Green # 输出提示信息
} # 结束代码块
Write-Host "============================================" -ForegroundColor Green # 输出提示信息

Read-Host "按任意键退出" # 执行脚本语句