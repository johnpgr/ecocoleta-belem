@echo off
setlocal
cd /d "%~dp0"

echo ============================================
echo        EcoColeta - Inicializacao
echo ============================================
echo.

if not exist ".venv\Scripts\python.exe" (
    echo [1/4] Criando ambiente Python...
    python -m venv .venv
    if errorlevel 1 (
        echo.
        echo ERRO: Python nao encontrado.
        echo Instale o Python e marque "Add Python to PATH".
        pause
        exit /b 1
    )
)

echo [2/4] Instalando dependencias do Django...
call ".venv\Scripts\python.exe" -m pip install -r requirements.txt
if errorlevel 1 (
    echo.
    echo ERRO ao instalar dependencias Python.
    pause
    exit /b 1
)

echo [3/4] Preparando banco Django...
cd backend
call "..\.venv\Scripts\python.exe" manage.py migrate
if errorlevel 1 (
    echo.
    echo ERRO nas migracoes do Django.
    pause
    exit /b 1
)
if not exist "db.sqlite3.pontos" (
    call "..\.venv\Scripts\python.exe" manage.py loaddata pontos_coleta
    if not errorlevel 1 echo ok> db.sqlite3.pontos
)
cd ..

echo [4/4] Instalando dependencias do frontend...
if not exist "frontend\node_modules" (
    cd frontend
    call npm install
    if errorlevel 1 (
        echo.
        echo ERRO: npm install falhou.
        echo Verifique se o Node.js esta instalado.
        pause
        exit /b 1
    )
    cd ..
)

echo.
echo Iniciando backend e frontend...
start "EcoColeta - Django" cmd /k "cd /d ""%~dp0backend"" && ""%~dp0.venv\Scripts\python.exe"" manage.py runserver"
start "EcoColeta - React" cmd /k "cd /d ""%~dp0frontend"" && npm run dev"

timeout /t 5 /nobreak >nul
start "" "http://localhost:5173/"

echo.
echo Sistema iniciado.
echo Frontend: http://localhost:5173/
echo Backend:  http://127.0.0.1:8000/
echo.
endlocal
