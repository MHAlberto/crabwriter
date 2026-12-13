# Desarrollo

Rust 1.96.0 con rustfmt y Clippy. En Windows x64 se requiere un enlazador MSVC y Windows SDK. En Linux instala las cabeceras de OpenGL, Wayland y xkbcommon y configura el portal de escritorio para los diálogos. GitHub Actions ejecuta compilación y pruebas en Ubuntu 24.04, macOS 15 y Windows. La cobertura de escritorios físicos es parcial. El comando inicial es `cargo fetch --locked`. Con la caché completa se puede trabajar con CARGO_NET_OFFLINE=true.

```text
cargo run --locked
cargo metadata --format-version 1 --no-deps --locked
cargo xtask verify
cargo test --workspace --locked -- --include-ignored
cargo run --features visual-smoke --locked -- --visual-smoke
cargo run --release --locked -p crabwriter-editor --example latency
cargo xtask package
cargo xtask installer
```

verify encadena formato, Clippy estricto, pruebas, compilación release y rustdoc. La variante include-ignored requiere Typst en PATH. El recorrido abre una ventana con perfil temporal, toma capturas de su propio framebuffer en artifacts/ y termina. No prueba ventanas en primer plano. Para un ensayo manual usa un directorio nuevo mediante CRABWRITER_DATA_DIR.

package genera dist/, inventario de licencias, ZIP y SHA-256. Incluye avisos de dependencias directas y transitivas disponibles en sus manifiestos y archivos de licencia de raíz. El inventario incluye herramientas y dependencias de otros destinos. Requiere revisión humana antes de distribuir. installer requiere un host Windows x64 y MAKENSIS apuntando al ejecutable de NSIS o makensis en PATH. Se usó NSIS 3.12 y zlib. El instalador por usuario crea un acceso en Inicio y un desinstalador junto al ejecutable. El modo silencioso omite el acceso directo y el registro de .cw. La desinstalación conserva el perfil.

Las solicitudes de cambio deben describir impacto sobre datos, pruebas ejecutadas, limitaciones y forma de reproducir cualquier regresión. Mantén Cargo.lock actualizado junto a cada cambio de manifiesto.

Si el ejecutable de dist está abierto, define CRABWRITER_SIDE_BY_SIDE=1 antes de empaquetar. La copia nueva se crea en dist/actual. El ZIP se publica por reemplazo después de terminar la escritura. Los descargadores requieren CRABWRITER_INSTALLER_SHA256 al compilar. El flujo release.yml prepara cada huella desde su propio instalador.

Para previsualizar la web usa `pwsh -File site/prepare.ps1` y abre artifacts/public/index.html. En producción pages.yml despliega desde main tras una publicación exitosa o por ejecución manual. Obtiene los tamaños desde la versión publicada. Si falta un archivo se detiene el despliegue. El empaquetador pasa la versión de Cargo a NSIS. Para inspeccionar los datos de una prueba usa siempre una copia de la plantilla .cw y un perfil temporal.
