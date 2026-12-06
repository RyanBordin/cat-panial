# Contribuindo com o Cat Panial

Contribuições são bem-vindas, desde quadros novos de animação até melhorias
no comportamento do gato ou correções de bugs.

## Rodando localmente

```bash
npm install
npm start
npm test
```

`npm test` roda os testes do cérebro do gato e das superfícies em Node puro,
sem abrir janela nenhuma. Para o resto (desenho, mouse, bandeja), teste
rodando `npm start`.

Variáveis de ambiente úteis:

- `CAT_PANIAL_DEBUG=1`: imprime no terminal, uma vez por segundo, o estado do
  gato e onde ele está pisando.
- `CAT_PANIAL_SMOKE=5000`: abre, roda 5 segundos e fecha (para testes
  automáticos).

## Desenhando quadros

Os quadros ficam em `src/cat/frames.js`. Cada quadro é uma lista de linhas
de texto, com `#` para pixel preenchido e `.` para vazio. Todos olham para a
direita e a última linha é o chão (o renderer espelha quando o gato vira).
A janela do gato tem 24×20 pixels de desenho; mantenha os quadros dentro
disso.

Se mudar o quadro `sit_a` (o gato sentado), rode `npm run icons` para gerar
de novo a logo (`build/icon.png`, `build/icon.ico`) e o ícone da bandeja
(`src/icons/`). Não edite esses arquivos à mão: eles saem do quadro.

## Mexendo no comportamento do gato

Tudo o que o gato decide e como ele se move mora em `src/cat/brain.js`, que
não depende do Electron. As constantes de ajuste (velocidade, gravidade,
altura do pulo, alcance) estão no objeto `TUNING` no topo do arquivo, em
"pixels do desenho" (multiplicados pelo tamanho escolhido na bandeja).

`src/main.js` só junta as peças: lê as janelas abertas, monta as superfícies
(`src/world/surfaces.js`), avança o cérebro 60 vezes por segundo, move a
janelinha do gato e manda o quadro atual para o `renderer.js` desenhar.

## Dependências

Além do Electron, o projeto usa o [koffi](https://koffi.dev/) para chamar a
API do Windows e descobrir onde estão as janelas abertas. Se ele não
carregar, o gato continua funcionando, só que sem subir nas janelas.

## Estilo de código

- JavaScript puro, sem framework de UI.
- ES modules em todo lugar, exceto `preload.cjs`, que precisa ser CommonJS
  porque scripts de preload em sandbox do Electron não suportam ESM.

## Reportando problemas

Abra uma issue descrevendo o sistema operacional, a versão do Cat Panial e o
que aconteceu. Prints ou um GIF ajudam bastante para bugs visuais.
