#!/bin/bash
# RAM Cleanup Script for macOS
# Usage: ./cleanup.sh

echo "🧹 Iniciando limpieza de RAM..."
echo ""

# 1. Mostrar estado actual
echo "📊 Estado ANTES de la limpieza:"
ramctl status
echo ""

# 2. Limpiar cache de DNS
echo "🔧 Limpiando cache DNS..."
sudo dscacheutil -flushcache
sudo killall -HUP mDNSResponder
echo "✓ Cache DNS limpiado"
echo ""

# 3. Purge de memoria (requiere sudo)
echo "💾 Ejecutando purge de memoria..."
echo "   (Esto puede tomar 30-60 segundos...)"
sudo purge
echo "✓ Purge completado"
echo ""

# 4. Limpiar archivos temporales
echo "🗑️  Limpiando archivos temporales..."
rm -rf ~/Library/Caches/com.apple.Safari/WebKitCache/*
rm -rf ~/Library/Caches/Google/Chrome/Default/Cache/*
rm -rf ~/Library/Caches/BraveSoftware/Brave-Browser/Default/Cache/*
echo "✓ Caches de navegadores limpiados"
echo ""

# 5. Mostrar estado final
echo "📊 Estado DESPUÉS de la limpieza:"
ramctl status
echo ""

echo "✅ Limpieza completada!"
echo ""
echo "💡 Tip: Si aún tienes RAM alta, considera cerrar aplicaciones:"
echo "   - ramctl top -c 10"
echo "   - kill -9 <PID>"
