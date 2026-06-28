# 🦀 Hello ESP32 Rust ⚙️

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![ESP32](https://img.shields.io/badge/ESP32-%23E7352C.svg?style=for-the-badge&logo=espressif&logoColor=white)
![Cargo](https://img.shields.io/badge/cargo-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![Xtensa](https://img.shields.io/badge/Architecture-Xtensa-%23333333.svg?style=for-the-badge)

<p align="center">
  <strong>Un proyecto base profesional para el desarrollo de aplicaciones embebidas en el microcontrolador ESP32 clásico (arquitectura Xtensa) utilizando Rust.</strong>
</p>

---

## 📖 Descripción del Proyecto

Este repositorio proporciona un punto de partida sólido y estructurado para compilar, flashear y ejecutar código Rust directamente sobre una placa ESP32. Está configurado para aprovechar al máximo las herramientas del ecosistema `esp-rs`.

## 🛠️ Tecnologías y Herramientas

* **Lenguaje:** [Rust](https://www.rust-lang.org/)
* **Microcontrolador:** ESP32 (Classic) - Arquitectura Xtensa
* **Toolchain Management:** `espup`
* **Flasheo y Monitorización:** `espflash` / `cargo-espflash`

---

## 🚀 Requisitos Previos

Dado que la arquitectura Xtensa no está soportada de forma nativa por el compilador estándar de Rust (basado en el LLVM oficial), es necesario configurar un toolchain específico proporcionado por Espressif.

### 1. Instalación de `espup`

`espup` es la utilidad oficial para instalar y gestionar el ecosistema Rust para los procesadores Xtensa de Espressif.

```bash
# Instalar la herramienta espup vía Cargo
cargo install espup

# Instalar y configurar el toolchain de Xtensa
espup install
```

> **⚠️ Importante:** Tras la instalación, `espup` generará un script con las variables de entorno necesarias (por defecto `export-esp.sh` en Linux/macOS). Debes inyectar ("sourcear") este archivo en tu terminal actual:
> ```bash
> . $HOME/export-esp.sh
> ```
> *(Se recomienda añadir la línea anterior al archivo `.bashrc` o `.zshrc` de tu usuario para que se cargue automáticamente en cada nueva sesión).*

### 2. Instalación de `espflash`

`espflash` es una herramienta robusta, desarrollada en Rust, que facilita el flasheo de firmware compilado hacia las placas ESP32 y nos permite interactuar con su puerto serie.

```bash
cargo install cargo-espflash espflash
```

---

## ⚙️ Compilación y Ejecución

Una vez que el toolchain de Xtensa está configurado y activado, y las herramientas CLI están instaladas, probar el proyecto es un proceso sumamente fluido.

1. Conecta tu placa ESP32 al ordenador mediante un cable USB de datos.
2. Abre la terminal en el directorio raíz de este proyecto.
3. Ejecuta el siguiente comando para empaquetar, flashear y monitorizar:

```bash
cargo espflash flash --monitor
```

> **Nota:** Este comando compilará el código, detectará tu dispositivo automáticamente, flasheará el binario y por último, abrirá el monitor serie para ver los logs en tiempo real. Si tienes varios puertos serie activos, la herramienta te pedirá interactivamente que selecciones el correcto.

---

## 📁 Estructura del Proyecto

* **`src/main.rs`**: El corazón y punto de entrada de la aplicación. Contiene la lógica principal de inicialización y el bucle de ejecución del microcontrolador.
* **`Cargo.toml`**: Archivo de configuración donde se definen y gestionan las dependencias (crates) adaptadas para el entorno "embedded" (como `esp-hal`, `esp-backtrace`, etc.).
* **`.cargo/config.toml`**: Archivo vital de configuración local de Cargo. Indica que se debe utilizar el target de compilación `xtensa-esp32-none-elf` y define a `espflash` como el runner por defecto para el proyecto.

---

<p align="center">
  <i>Desarrollado para la comunidad de Rust Embedded 🦀</i>
</p>
