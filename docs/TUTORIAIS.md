# Tutoriais do RyujinXVI

## 1. Instalar e jogar pela primeira vez

1. Baixe `RyujinXVI-win64.zip` e `SHA256SUMS.txt` da [última versão](https://github.com/SEU_USUARIO/RyujinXVI/releases/latest).
2. No PowerShell, na pasta do download: `Get-FileHash -Algorithm SHA256 .\RyujinXVI-win64.zip`. O número tem que ser o mesmo do `SHA256SUMS.txt`.
3. Extraia numa pasta só dele, gravável e fora da pasta do jogo: `C:\RyujinXVI`. Não extraia só os `.exe`: a pasta `shader-replace` é obrigatória.
4. Abra `RyujinXVI.exe`. Se o Windows SmartScreen avisar (o programa não é assinado), clique em *Mais informações → Executar assim mesmo* — confira antes o SHA-256.
5. Siga o tutorial 2 (pasta do jogo), 3 (runtimes), 4 (perfil) e 5 (shaders). Depois **Jogar**.

## 2. Escolher a pasta ou o executável do jogo

- Aba **RyujinXVI → Jogo → Escolher o executável do jogo**: aponte o `game_scarlett_master.exe` da sua cópia. O launcher usa a pasta dele.
- Ou **Configurações → Pastas → Pasta do jogo → Procurar**: aponte a pasta que tem o `game_scarlett_master.exe`.
- O ponto verde ao lado do caminho diz que está certo. A versão suportada do executável é a 1.0.2.1 (o launcher mostra a versão encontrada).
- Na mesma tela: **Pasta de dados** (saves e `settings.ini`; padrão `%LOCALAPPDATA%\RyujinXVI\dados`) e **Cache de shaders** (padrão: a pasta `cache` do launcher). Se você já tinha um cache de outra instalação, aponte para ele e economize a primeira preparação.

## 3. Runtimes (Direct3D 12, DLSS, FSR, SDL3)

Aba **Sistema → Runtimes → Instalar recomendados**. O launcher baixa dos fabricantes (Microsoft, NVIDIA, AMD, Intel, libsdl) e confere o SHA-256 de cada um. Use **Reparar** se algum falhar na verificação.

## 4. Aplicar o perfil do seu PC

1. Aba **RyujinXVI → Seu PC e o perfil dele**. Confira processador, núcleos, caches, placa, memória e Windows.
2. Leia os **avisos** (Modo de Desenvolvedor, HAGS, notebook, placa experimental).
3. Abra *O que o perfil ajusta neste PC*: cada linha mostra o valor atual, o do perfil e o porquê.
4. Clique em **Aplicar perfil deste PC**. Vale na próxima vez que o jogo abrir.
5. Mexeu demais e piorou? **Opções do núcleo → Padrão + perfil deste PC**.

## 5. Preparar shaders e pipelines

- **RyujinXVI → Shaders e pipelines → Preparar agora** (ou **Preparar e jogar**).
- Modos: **Completa** (prepara tudo, recomendado na primeira vez), **Equilibrada** (o que você já jogou), **Rápida** (mais travadas em lugares novos).
- Refaça depois de: trocar o driver de vídeo, atualizar o RyujinXVI, trocar de placa.
- Na primeira partida depois da preparação o driver ainda monta as pipelines do cache dele (~1 minuto no menu).

## 6. Modo de Desenvolvedor e HAGS

- **Modo de Desenvolvedor**: Configurações do Windows → Sistema → Para desenvolvedores → Modo de Desenvolvedor: Ativado. Sem ele o Windows não deixa o driver parar de recompilar shaders em segundo plano (o fps demora a subir).
- **HAGS** (NVIDIA): Configurações → Sistema → Tela → Gráficos → Alterar configurações gráficas padrão → Agendamento de GPU acelerado por hardware: Ativado. Reinicie o PC.

## 7. F9, F10 e os presets do motor

- **F10** dentro do jogo: o menu de configurações (Imagem, Untested, Controles). Tudo o que você muda fica salvo no `settings.ini` para as próximas aberturas. As mesmas opções estão na aba **Configurações** do launcher, para ajustar antes de abrir.
- **F9**: painel de desempenho. Aperte de novo para o painel completo (1% low, GPU, CPU, RAM, VRAM, pipelines, linha *RyujinXVI versão perfil*).
- **Presets do motor** (aba RyujinXVI): escrevem de uma vez as opções da página Untested. **Desempenho** corta milhares de draws de dia (sombras e geometria leves, texturas nativas). **Nativo do jogo** volta tudo ao padrão. A primeira vez guarda `settings.ini.antes-do-preset`.
- O que mais pesa: o número de draws (distância de desenho, multidão, trânsito, sombras do sol). Resolução e modo do DLSS pesam pouco (a CPU é o limite).

## 8. Atualizar, ficar numa versão e voltar

- **RyujinXVI → Atualizações**: Automática (padrão), Perguntar ou Ficar nesta versão.
- **Versões anteriores**: escolha, confirme, o launcher instala e reinicia. Isso liga "Ficar nesta versão".
- Para voltar a receber as novas: escolha **Automática** de novo.
- Saves, `settings.ini`, `opcoes.ini`, runtimes e cache nunca são trocados por uma atualização.

## 9. Medir e mandar um benchmark

1. Jogue 10-15 minutos (rua de dia, dirigir, tiroteio, mira) e feche pelo menu.
2. **Logs → Abrir pasta de logs**; pegue o log da sessão.
3. `powershell -ExecutionPolicy Bypass -File ferramentas\analisar-log.ps1 <log>`.
4. Mande no Discord: o resultado, a etiqueta do perfil, processador, placa, RAM, resolução e upscaler.

Captura do Tracy: veja [`MEDICOES.md`](MEDICOES.md).

## 10. Compilar, PGO e publicar

Veja [`COMPILAR.md`](COMPILAR.md).
