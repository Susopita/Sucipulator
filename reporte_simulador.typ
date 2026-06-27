#set page(paper: "us-letter", margin: 2.5cm)
#set text(font: "Liberation Sans", size: 10.5pt)

#align(center)[
  #text(size: 20pt, weight: "bold")[Informe del Simulador RISC-V (RV32I)]
  #v(0.5em)
  #text(size: 11pt, style: "italic")[Desarrollado en Rust con Arquitectura Modular]
]

#v(1.5em)

= Introducción
Este documento detalla la arquitectura, el diseño y las características principales del simulador de CPU y memoria RAM para el conjunto de instrucciones *RISC-V de 32 bits (RV32I)*. El simulador ha sido implementado utilizando el lenguaje de programación *Rust*, garantizando eficiencia, seguridad de memoria en tiempo de ejecución y una alta modularidad.

= Arquitectura del Sistema
El diseño del simulador se divide en cuatro módulos ortogonales que desacoplan las diferentes responsabilidades del hardware simulado:

== 1. Gestión de Memoria (`FlatMemory`)
La memoria física se simula como un arreglo plano contiguo de bytes (`Vec<u8>`).
- *Little-Endian*: La conversión e interpretación de enteros (de 8, 16 y 32 bits) se realiza de forma Little-Endian nativa de manera interna.
- *Límites y Seguridad*: Cada operación de lectura/escritura es validada contra los límites del tamaño de memoria inicializado. Si se excede, arroja una excepción controlada del tipo `LoadAccessFault` o `StoreAccessFault`.

== 2. Decodificador Matemático (`Decoder`)
Contiene funciones dedicadas para la extracción matemática de campos binarios basadas en las especificaciones del estándar RISC-V:
- *Formatos Soportados*: R, I, S, B, U y J.
- *Extensión de Signo*: Se implementaron algoritmos algebraicos exactos para extender el signo de los campos de offset inmediato en saltos y operaciones aritméticas.
- *Desensamblado*: Las instrucciones decodificadas se traducen a texto legible por humanos para la consola de depuración interactiva.

== 3. Unidad Central de Procesamiento (`Cpu`)
Mantiene el estado interno del procesador simulado:
- *Program Counter (PC)*: Controla el flujo de ejecución de la máquina.
- *Registros*: Matriz de 32 registros generales (`x0` a `x31`).
- *Inmutabilidad de x0*: Mediante métodos de acceso seguro (`read_reg` y `write_reg`), se garantiza que el registro `x0` permanezca inmutable en `0x00000000` (las escrituras a él son ignoradas silenciosamente).
- *Validación de PC*: En cada salto o bifurcación se comprueba que el PC destino cumpla con la alineación obligatoria a 4 bytes, lanzando la excepción `InstructionAddressMisaligned` si falla.
- *Tabla de Despacho de la ALU*: Utiliza el enum `AluOp` para centralizar la evaluación y ejecución de operaciones lógicas, aritméticas y de desplazamiento, logrando un código limpio y acoplado a funciones independientes.

== 4. Interfaz de Línea de Comandos Interactiva (CLI)
El simulador compila a un ejecutable optimizado en `./build/awesome-simulator` y permite depuración interactiva con comandos:
- `step`: Ejecuta una instrucción simple mostrando su decodificación.
- `pc`: Muestra la dirección del Program Counter actual.
- `regs`: Renderiza el grid completo de los 32 registros.
- `mem <addr> <size>`: Muestra un volcado hexadecimal formateado con traducción ASCII de la RAM.

= Validación de Estabilidad
El simulador cuenta con una suite de *33 pruebas unitarias e integradas* que validan:
1. El enmascaramiento binario y la extensión de signo de todos los formatos (R, I, S, B, U, J).
2. Las operaciones aritmético-lógicas (`eval_alu`) y bifurcaciones.
3. El comportamiento del procesador frente a fallos de alineación en saltos y accesos a memoria fuera de límites.
4. La simulación de bucles de sumatoria binaria con parada automática en la instrucción `EBREAK`.

A través del entorno Nix y los comandos `cargo check`, `cargo clippy` y `cargo test`, se garantiza que el codebase posee un factor de warning de 0 y un cumplimiento estricto de los estándares de Rust.

= Recursos y Enlaces Externos
Para explorar el código fuente, la documentación del proyecto y la demostración en video del simulador, puede acceder a los siguientes enlaces:
- *Repositorio de Git*: #link("https://github.com/Susopita/Sucipulator")[github.com/Susopita/Sucipulator]
- *Video Demostrativo y Código Fuente (Google Drive)*: #link("https://drive.google.com/drive/folders/1faRNyQciBI7uR2HirUxUAxs_7D4QB14v?usp=sharing")[Carpeta de Google Drive]
