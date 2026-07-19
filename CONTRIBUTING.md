# Contribuindo com o Cat Panial

Contribuições são bem-vindas — desde um sprite pack novo até melhorias no
comportamento do gato ou correções de bugs.

## Rodando localmente

```bash
npm install
npm start
```

Não existe suíte de testes automatizados no momento (o projeto é
essencialmente uma interface interativa). Teste manualmente rodando `npm
start` e observando o gato andar, dormir, acordar, ser arrastado e o clique
fechando o programa.

## Enviando um sprite pack novo

A forma mais fácil de contribuir: veja
[`assets/sprites/README.md`](assets/sprites/README.md) para o formato de
`manifest.json` + `spritesheet.png`, crie sua pasta em `assets/sprites/`, e
abra um Pull Request. Não precisa tocar em nenhum arquivo `.js`.

## Mexendo no comportamento do gato

A máquina de estados (idle → andar → dormir → acordar, temporizadores,
arraste, clique) mora inteira em `src/main.js` — é o "cérebro" do gato, e
roda no processo principal do Electron porque precisa mover a própria
janela (`BrowserWindow.setPosition`) e ler os limites do monitor atual.

O `src/renderer.js` só sabe desenhar a animação correspondente ao estado
atual que o `main.js` manda por IPC — ele não decide nada sozinho, exceto
diferenciar um clique de um arraste (olhando a distância percorrida entre
`mousedown` e `mouseup`).

Constantes que provavelmente você vai querer ajustar estão todas no topo de
`src/main.js`: velocidade de andar (`WALK_SPEED`), duração de cada estado,
chance de dormir (`SLEEP_CHANCE`), etc.

## Estilo de código

- JavaScript puro, sem framework de UI (o "renderer" é só canvas + DOM).
- ES modules (`import`/`export`) em todo lugar, exceto `preload.cjs`, que
  precisa ser CommonJS porque scripts de preload em sandbox do Electron não
  suportam ESM.
- Sem dependências de runtime além do próprio Electron — o objetivo é manter
  o projeto simples de auditar e fácil de builder para qualquer pessoa.

## Reportando problemas

Abra uma issue descrevendo o sistema operacional, versão do Cat Panial e o
que aconteceu. Prints ou um GIF ajudam bastante para bugs visuais.
