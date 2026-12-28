# Decisões em aberto

Nada aqui está fechado. Cada item traz uma recomendação para ser questionada; ao decidir,
registre a escolha e o motivo.

## 1. De onde vem o áudio?

É a decisão que mais muda o projeto.

- **Servidor próprio** com arquivos nossos e faixas de licença livre (recomendado): controle total,
  mas catálogo pequeno.
- **librespot**: catálogo do Spotify, mas não é oficial, exige Premium e
  [não funciona em contas mais novas](https://github.com/librespot-org/librespot/issues/1649).
- **Controlar o app do Spotify pela API**: oficial, mas o app pesado continua aberto.

## 2. Qual é o diferencial?

O [`spotify-player`](https://github.com/aome510/spotify-player) já é um player de terminal completo.
O que o ONDA faz que ele não faz? Candidatos: leveza medida, servidor próprio, playlists entre serviços.

## 3. O que entra na primeira versão?

- Recomendado: listar músicas do servidor, apertar Enter e ouvir.
- Organizar playlists do Spotify.
- Transferir playlists entre Spotify, Deezer e YouTube Music. A
  [política do Spotify](https://developer.spotify.com/policy/) permite levar os metadados das playlists
  do próprio usuário. Falta confirmar o acesso à API do Deezer e as cotas do YouTube.
- Buscar uma música pelo nome e baixar. Recomendado: só de fontes com licença livre.

## 4. Rust e Go, ou só Rust?

Go se justifica se houver servidor próprio (item 1). Sem servidor, só Rust é mais simples.

## 5. O que significa "leve"?

Definir metas mensuráveis: memória, tempo de abertura e tamanho do binário.

## 6. Como dividir o trabalho?

Por linguagem (um no player, outro no servidor) ou por funcionalidade, com os dois mexendo em tudo?

## 7. Plataformas e licença

Quais sistemas suportar primeiro? Qual licença usar no repositório público?
