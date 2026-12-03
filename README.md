# Number Checker

App Android em Rust para conferir números no estilo bingo. Você tem uma lista de números embaralhados (padrão: 1 a 200) e toca em cada número que encontrar. No fim, o app mostra quais números faltam.

Publicado por **BWSmartApps** (bwsmartapps@gmail.com).

## Funções

- Tela inicial para escolher quantos números checar antes de começar (padrão **200**): botões −100, −10, −1, +1, +10, +100 (de 1 a 9999) e atalhos 50, 100, 200 e 500.
- Grade com os números de 1 até a quantidade escolhida.
- Tocar num número marca o número em verde. Tocar de novo desmarca.
- Contador no topo: `Marcados: X / N` e `Faltam: Y`, com barra de progresso.
- **Relatório** com os números faltantes em ordem crescente e botão **Copiar texto**.
- **Resetar** apaga todas as marcações e volta para a tela de escolher a quantidade (pede confirmação antes).
- A conferência fica salva automaticamente. Se você fechar o app no meio, ele reabre direto na grade, com as marcações.

Exemplo de relatório:

```
Number Checker - Relatório
Total de números: 200
Marcados: 187
Faltantes: 13

Números faltantes:
7, 15, 48, 63, 70, 89, 101, 111, 117, 119, 131, 138, 159
```

## Baixar o APK

Cada push na branch `main` gera o APK pelo GitHub Actions:

- **Releases** do repositório: arquivo `NumberChecker.apk` da versão mais recente.
- Ou na aba **Actions**: abra a execução mais recente e baixe o artefato `NumberChecker-apk`.

### Assinatura do APK

Para que as atualizações instalem por cima da versão anterior sem perder os dados, o APK precisa ser sempre assinado com a mesma chave. O workflow faz assim:

1. Se existirem os secrets `ANDROID_KEYSTORE_BASE64` e `ANDROID_KEYSTORE_PASSWORD`, usa essa chave. Essa é a opção recomendada.
2. Senão, usa uma chave guardada no cache do GitHub Actions, criada no primeiro build. O cache expira se ficar 7 dias sem builds. Se expirar, a chave muda e será preciso desinstalar o app antes de instalar a nova versão.

Para criar sua própria chave e cadastrar os secrets:

```bash
keytool -genkeypair -keystore release.keystore -storetype PKCS12 -alias numberchecker \
  -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=BWSmartApps, O=BWSmartApps, C=BR"
base64 -w0 release.keystore   # conteúdo do secret ANDROID_KEYSTORE_BASE64
```

## Desenvolvimento

- Interface: [egui/eframe](https://github.com/emilk/egui) (renderização OpenGL ES).
- Empacotamento: [cargo-apk](https://crates.io/crates/cargo-apk).

```bash
cargo test                      # testes da lógica
cargo run --example desktop     # versão desktop, só para testar a interface no computador

# APK (precisa de Android SDK + NDK configurados)
rustup target add aarch64-linux-android armv7-linux-androideabi
cargo install cargo-apk
cargo apk build --release --lib
```

Estrutura:

- `src/state.rs`: lógica da conferência (marcações, contagem, relatório, salvar e carregar).
- `src/lib.rs`: interface e ponto de entrada no Android (`android_main`).
- `src/platform.rs`: onde salvar os dados e como copiar texto (no Android, pelo ClipboardManager via JNI).
- `res/`: ícone do app.
