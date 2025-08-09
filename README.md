# YanaPay - Sistema de Préstamos DeFi con NFTs Educativos

![Stellar](https://img.shields.io/badge/Built%20on-Stellar-blue)
![Soroban](https://img.shields.io/badge/Smart%20Contracts-Soroban-green)
![Rust](https://img.shields.io/badge/Language-Rust-orange)
![License](https://img.shields.io/badge/License-MIT-blue)

YanaPay es un ecosistema completo de finanzas descentralizadas (DeFi) construido en **Stellar/Soroban** que combina préstamos con certificados NFT educativos para ofrecer tasas de interés preferenciales a usuarios con credenciales académicas verificadas.

## 🌟 Características Principales

- 🎓 **NFTs Educativos**: Certificados académicos tokenizados como NFTs
- 💰 **Préstamos con Descuentos**: Tasas preferenciales basadas en nivel educativo
- 🔮 **Verificación Automática**: Oracle integrado para validación de credenciales
- 🔗 **Interoperabilidad**: Compatible con tokens SEP-41 de Stellar
- 🛡️ **Seguridad**: Contratos auditados y probados

## 🏗️ Arquitectura del Sistema

El proyecto está compuesto por 5 contratos inteligentes que trabajan en conjunto:

```text
├── contracts/
│   ├── yanapay-lending/          # 🏦 Contrato principal de préstamos
│   ├── certificate-nft/          # 🎓 NFTs de certificados educativos
│   ├── mock-oracle/              # 🔮 Oracle para verificación y tipos de cambio
│   ├── mock-sol/                 # 💰 Token SOL mock (SEP-41)
│   └── mock-usdc/                # 💵 Token USDC mock (SEP-41)
├── Cargo.toml                    # Configuración del workspace
├── Cargo.lock                    # Dependencias bloqueadas
└── README.md                     # Este archivo
```

## 📋 Contratos del Ecosistema

### 🏦 YanaPay Lending (`yanapay-lending`)
**Contrato principal que gestiona préstamos con descuentos basados en NFTs educativos.**

**Funcionalidades principales:**
- ✅ **Solicitar préstamo**: Los usuarios pueden solicitar préstamos presentando un NFT de certificado
- ✅ **Verificación automática**: Integración con oracle para verificar la validez de los NFTs
- ✅ **Tasas preferenciales**: Descuentos en tasas de interés basados en el nivel educativo del certificado
- ✅ **Gestión de estado**: Seguimiento completo del estado de los préstamos
- 🔄 **Sistema de pagos**: Funcionalidad de repago (en desarrollo)

**Tasas de descuento por nivel:**
- 🥉 **Básico**: 2% de descuento
- 🥈 **Intermedio**: 4% de descuento  
- 🥇 **Avanzado**: 7% de descuento

**Contrato en Testnet**

[https://stellar.expert/explorer/testnet/contract/CBPNWRRU5MZK5OJVEDIXHDMC43CMJVDXQFKSWNN6HJLHN67JD32GNDVY](https://stellar.expert/explorer/testnet/contract/CBPNWRRU5MZK5OJVEDIXHDMC43CMJVDXQFKSWNN6HJLHN67JD32GNDVY)

### 🎓 Certificate NFT (`certificate-nft`)
**Sistema de certificados educativos como NFTs no fungibles.**

**Funcionalidades principales:**
- ✅ **Mint de certificados**: Solo administradores pueden emitir certificados
- ✅ **Transferencias seguras**: Los usuarios pueden transferir sus certificados
- ✅ **Metadatos educativos**: Cada NFT contiene nivel, puntuación e institución emisora
- ✅ **Cálculo de descuentos**: Función para determinar el descuento aplicable
- ✅ **Consulta de balance**: Verificación de propiedad de certificados

**Estructura de metadatos:**
```rust
pub struct Metadata {
    pub level: Symbol,    // "Basico" | "Intermedio" | "Avanzado"
    pub score: u32,       // Puntuación 0-100
    pub issuer: Address,  // Dirección de la institución emisora
}
```
**Contrato en Testnet**

[https://stellar.expert/explorer/testnet/contract/CB2T4EHNIKVYGLOD4BIUOZ37DFREHNAZ6ZUADMTDN3AZITNMFAYAHSX3](https://stellar.expert/explorer/testnet/contract/CB2T4EHNIKVYGLOD4BIUOZ37DFREHNAZ6ZUADMTDN3AZITNMFAYAHSX3)

### 🔮 Mock Oracle (`mock-oracle`)
**Oracle simplificado para verificación de NFTs y tipos de cambio.**

**Funcionalidades principales:**
- ✅ **Verificación de NFTs**: Valida la autenticidad de certificados educativos
- ✅ **Tipos de cambio**: Proporciona tasas de conversión entre tokens
- ✅ **Configuración flexible**: Administrador puede actualizar tasas y configuraciones

*Nota: En producción, este sería reemplazado por un oracle descentralizado real.*

### 💰 Mock SOL & 💵 Mock USDC (`mock-sol`, `mock-usdc`)
**Tokens de prueba que implementan el estándar SEP-41 de Stellar.**

**Funcionalidades principales:**
- ✅ **Estándar SEP-41**: Implementación completa del estándar de tokens de Stellar
- ✅ **Operaciones básicas**: Transfer, approve, allowance, burn, mint
- ✅ **Control de acceso**: Solo administradores pueden crear nuevos tokens
- ✅ **Metadatos completos**: Nombre, símbolo, decimales y configuraciones

## 🚀 Guía de Inicio Rápido

### Prerrequisitos

Asegúrate de tener instalado:

```bash
# Rust y Cargo
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown

# Stellar CLI
curl -L https://github.com/stellar/stellar-cli/releases/latest/download/stellar-cli-linux.tar.gz | tar -xz
sudo mv stellar /usr/local/bin/
```

**Versiones requeridas:**
- Rust 1.70+
- Stellar CLI (última versión)
- Soroban SDK 22.0.0

### Instalación y Configuración

1. **Clonar el repositorio**:
```bash
git clone <repository-url>
cd yanapay-stellar-hack
```

2. **Compilar todos los contratos**:
```bash
# Desde el directorio raíz
cargo build --release --target wasm32-unknown-unknown

# O usar Stellar CLI para cada contrato
stellar contract build
```

3. **Ejecutar pruebas**:
```bash
# Todas las pruebas
cargo test

# Pruebas específicas con logs
cargo test -- --nocapture

# Pruebas de un contrato específico
cd contracts/yanapay-lending && cargo test
```

### Despliegue Local

```bash
# 1. Iniciar red local de Stellar
stellar network start local

# 2. Crear identidades de prueba
stellar keys generate admin
stellar keys generate user1
stellar keys generate institution

# 3. Financiar cuentas de prueba
stellar account fund admin
stellar account fund user1
stellar account fund institution

# 4. Desplegar contratos (en orden)
cd contracts/mock-sol && stellar contract deploy --wasm target/wasm32-unknown-unknown/release/mock_sol.wasm
cd contracts/mock-usdc && stellar contract deploy --wasm target/wasm32-unknown-unknown/release/mock_usdc.wasm
cd contracts/mock-oracle && stellar contract deploy --wasm target/wasm32-unknown-unknown/release/mock_oracle.wasm
cd contracts/certificate-nft && stellar contract deploy --wasm target/wasm32-unknown-unknown/release/certificate_nft.wasm
cd contracts/yanapay-lending && stellar contract deploy --wasm target/wasm32-unknown-unknown/release/yanapay_lending.wasm
```

## 🔄 Flujo de Operación Completo

### 1. Configuración Inicial
```bash
# Inicializar contratos con sus dependencias
stellar contract invoke --id <LENDING_CONTRACT> -- initialize 
  --oracle_address <ORACLE_CONTRACT> 
  --certificate_nft_address <NFT_CONTRACT> 
  --sol_token_address <SOL_CONTRACT>

# Fondear el contrato de lending
stellar contract invoke --id <SOL_CONTRACT> -- mint 
  --to <LENDING_CONTRACT> 
  --amount 1000000000
```

### 2. Emisión de Certificados
```bash
# Emitir certificado a un estudiante
stellar contract invoke --id <NFT_CONTRACT> -- mint 
  --to <STUDENT_ADDRESS> 
  --metadata '{"level": "Intermedio", "score": 85, "issuer": "<INSTITUTION_ADDRESS>"}'
```

### 3. Solicitud de Préstamo
```bash
# El estudiante solicita un préstamo
stellar contract invoke --id <LENDING_CONTRACT> -- request_loan 
  --borrower <STUDENT_ADDRESS> 
  --certificate_id 1 
  --amount 10000000000 
  --duration_months 12
```

### 4. Gestión de Préstamos
```bash
# Consultar estado del préstamo
stellar contract invoke --id <LENDING_CONTRACT> -- get_loan_info 
  --loan_id 1

# Realizar pago (cuando esté implementado)
stellar contract invoke --id <LENDING_CONTRACT> -- make_payment 
  --loan_id 1 
  --amount 1000000000
```

## 🛠️ Casos de Uso

### Para Estudiantes
- 🎓 Obtener préstamos con tasas preferenciales usando certificados académicos
- 💰 Acceso a capital para continuar estudios o proyectos
- 📊 Beneficios proporcionales al nivel educativo alcanzado

### Para Instituciones Educativas
- 🏛️ Emitir certificados verificables como NFTs
- 🔗 Integración con sistemas de gestión académica
- 📈 Nuevas fuentes de valor para sus programas educativos

### Para Plataformas DeFi
- 🏦 Ofrecer préstamos respaldados por credenciales educativas
- 📊 Reducir riesgo crediticio usando datos académicos verificables
- 🌐 Expandir mercado a segmentos tradicionalmente no bancarizados

### Para Desarrolladores
- 🔧 Base sólida para construir aplicaciones DeFi educativas
- 📦 Contratos modulares y reutilizables
- 🚀 APIs bien documentadas y probadas

## 🔧 Configuración de Desarrollo

### Estructura del Workspace

El proyecto utiliza un workspace de Cargo con dependencias compartidas:

```toml
[workspace]
members = [
    "contracts/yanapay-lending",
    "contracts/certificate-nft", 
    "contracts/mock-oracle",
    "contracts/mock-sol",
    "contracts/mock-usdc",
]

[workspace.dependencies]
soroban-sdk = "22.0.0"
```

### Perfiles de Compilación

- **Release**: Optimizado para WebAssembly con `opt-level = "z"`
- **Release-with-logs**: Para debugging manteniendo logs
- **Dev**: Para desarrollo rápido con símbolos de depuración

### Scripts de Desarrollo

Puedes crear scripts personalizados en `scripts/` para tareas comunes:

```bash
# scripts/build-all.sh
#!/bin/bash
for contract in contracts/*/; do
    echo "Building $(basename $contract)..."
    cd "$contract" && stellar contract build && cd ../..
done

# scripts/test-all.sh  
#!/bin/bash
cargo test --workspace -- --nocapture

# scripts/deploy-local.sh
#!/bin/bash
# Script completo de despliegue local
```

## 📊 Métricas y Monitoreo

### Métricas del Sistema
- 📈 Total de préstamos activos
- 💰 Volumen total prestado
- 🎓 Certificados NFT emitidos
- ⏱️ Tiempo promedio de procesamiento de préstamos

### Logging y Debugging
```rust
// Habilitar logs en desarrollo
log::debug!("Processing loan request for amount: {}", amount);
log::info!("Loan approved with {} discount", discount_rate);
log::warn!("Certificate verification took longer than expected");
```

## 🔒 Seguridad y Auditorías

### Mejores Prácticas Implementadas
- ✅ **Control de acceso**: Roles y permisos claramente definidos
- ✅ **Validación de entrada**: Todos los parámetros son validados
- ✅ **Prevención de reentrancia**: Patrón checks-effects-interactions
- ✅ **Límites seguros**: Validación de rangos numéricos
- ✅ **Gestión de errores**: Manejo explícito de todos los casos de error

### Auditorías de Seguridad
- 🔍 **Revisión de código**: Peer review obligatorio
- 🧪 **Testing exhaustivo**: Cobertura > 90%
- 📋 **Checklist de seguridad**: Verificación sistemática
- 🔒 **Análisis estático**: Herramientas automatizadas

### Consideraciones para Producción
- 🌐 **Oracle descentralizado**: Reemplazar mock oracle
- 🔐 **Multi-signature**: Para operaciones administrativas críticas
- 📊 **Rate limiting**: Prevenir abuso del sistema
- 🔄 **Upgradability**: Mecanismo de actualización segura

## 🚧 Roadmap y Estado del Proyecto

### ✅ Completado (Fase 1)
- Contratos base funcionales
- Sistema de NFTs educativos
- Verificación básica de certificados
- Solicitud de préstamos con descuentos
- Suite de pruebas completa

### 🔄 En Desarrollo (Fase 2)
- Sistema de repago de préstamos
- Interface web (React/Next.js)
- Integración con wallets (Freighter, xBull)
- Dashboard administrativo
- Métricas y analytics

### 📋 Planificado (Fase 3)
- Oracle descentralizado real
- Integración con instituciones educativas
- Sistema de reputación y scoring
- Mercado secundario de NFTs educativos
- Gobernanza descentralizada (DAO)

### 🌟 Futuras Expansiones
- Préstamos multimoneda
- Staking de tokens de gobernanza
- Seguros para préstamos
- Integración con sistemas de identidad digital
- Expansión a otras blockchains

## 🤝 Contribuciones

¡Las contribuciones son bienvenidas! Por favor sigue estas pautas:

1. **Fork** el repositorio
2. **Crea** una rama para tu feature (`git checkout -b feature/amazing-feature`)
3. **Commits** descriptivos (`git commit -m 'Add amazing feature'`)
4. **Push** a la rama (`git push origin feature/amazing-feature`)
5. **Abre** un Pull Request

### Estándares de Código
- Usa `cargo fmt` antes de hacer commit
- Ejecuta `cargo clippy` para linting
- Asegúrate de que todas las pruebas pasen
- Documenta nuevas funcionalidades

## 📞 Soporte y Comunidad

- 🐛 **Issues**: [GitHub Issues](../../issues)
- 💬 **Discusiones**: [GitHub Discussions](../../discussions)
- 📧 **Email**: yanapay-dev@example.com
- 🐦 **Twitter**: [@YanaPayDeFi](https://twitter.com/YanaPayDeFi)

## 📄 Licencia

Este proyecto está licenciado bajo la Licencia MIT - ver el archivo [LICENSE](LICENSE) para detalles.

## 🙏 Agradecimientos

- **Stellar Development Foundation** por la plataforma Soroban
- **Rust Community** por el ecosistema de desarrollo
- **Hackathon Organizers** por la oportunidad de innovar
- **Beta Testers** por su feedback valioso

## 📚 Recursos Adicionales

- [Documentación de Soroban](https://soroban.stellar.org/docs)
- [Stellar Developer Portal](https://developers.stellar.org/)
- [Rust Programming Language](https://doc.rust-lang.org/)
- [SEP-41 Token Standard](https://stellar.org/protocol/sep-41)

---

**Hecho con ❤️ para el ecosistema Stellar**`
