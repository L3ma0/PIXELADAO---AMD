import { icons } from './controls'

export type HomeTone = 'ready' | 'setup' | 'busy' | 'warn' | 'error'

export interface HomePageModel {
  appVersion: string
  gameName: string
  gamePath: string
  enginePath: string
  gpu: string
  runtimeSummary: string
  status: string
  statusDetail: string
  tone: HomeTone
  shaderStatus: string
  shaderDescription: string
  setupMarkup: string
  quickSettingsMarkup: string
  ready: boolean
  playing: boolean
  shadersBusy: boolean
}

function escapeHtml(value: string): string {
  return value.replace(/[&<>"']/g, char => ({
    '&': '&amp;',
    '<': '&lt;',
    '>': '&gt;',
    '"': '&quot;',
    "'": '&#39;',
  })[char]!)
}

export function pixelLogoSvg(className: string): string {
  const gradientId = `pixel-mark-gradient-${className.replace(/[^a-z0-9_-]/gi, '-')}`
  return `<svg class="${className}" viewBox="0 0 64 64" aria-hidden="true">
    <defs><linearGradient id="${gradientId}" x1="0" y1="1" x2="1" y2="0">
      <stop offset="0" stop-color="#7b2cff"/><stop offset=".56" stop-color="#d72cff"/><stop offset="1" stop-color="#ff67b7"/>
    </linearGradient></defs>
    <path fill="url(#${gradientId})" d="M8 8h48v36H20v12H8V8zm12 12v16h24V20H20z"/>
    <path fill="#ff94d4" d="M8 8h12v12H8z" opacity=".72"/>
    <path fill="#7b2cff" d="M8 44h12v12H8z" opacity=".72"/>
  </svg>`
}

function stateIcon(tone: HomeTone): string {
  if (tone === 'ready') return icons.check
  if (tone === 'busy') return icons.spark
  if (tone === 'error') return icons.close
  return icons.info
}

export function renderHome(model: HomePageModel): string {
  const mode = model.playing ? 'playing' : 'play'
  const installState = model.ready ? 'Pronto para jogar' : 'Finalize a instalação'
  const engineName = model.enginePath ? model.enginePath.split(/[\\/]/).pop() ?? 'vodka.exe' : 'vodka.exe não localizado'
  const details = model.gamePath || 'Escolha a pasta que contém game_scarlett_master.exe.'
  const primaryLabel = model.playing ? 'PARAR' : model.shadersBusy ? 'PREPARANDO' : 'JOGAR'

  return `
    <section class="home-screen" data-home-mode="${mode}" aria-label="Página inicial do Pixeladão">
      <div class="home-scene" aria-hidden="true"></div>
      <div class="home-main">
        <article class="home-card home-install-card">
          <div class="home-install-thumb" role="img" aria-label="Paisagem urbana ao pôr do sol"></div>
          <div class="home-card-copy">
            <span class="home-eyebrow">SUA INSTALAÇÃO</span>
            <h2>${escapeHtml(model.gameName || 'GTA VI')}</h2>
            <p class="home-path" title="${escapeHtml(details)}">${escapeHtml(details)}</p>
            <p class="home-engine">Motor · ${escapeHtml(engineName)}</p>
            <span class="home-state home-state-${model.ready ? 'ready' : 'setup'}">
              ${model.ready ? icons.check : icons.info}<span>${installState}</span>
            </span>
          </div>
          <span class="home-status-pip ${model.ready ? 'is-ready' : ''}" aria-hidden="true"></span>
          ${model.ready
            ? `<button class="home-card-link" type="button" data-jump-settings="game" aria-label="Ver detalhes da instalação">${icons.spark}<span>Ver detalhes</span>${icons.arrowRight}</button>`
            : `<div class="home-setup-inline">${model.setupMarkup}</div>`}
        </article>

        <section class="home-play-orbit" aria-label="Ação principal">
          <div class="home-orbit-glow" aria-hidden="true"></div>
          <div class="home-orbit-rings" aria-hidden="true"><span></span><span></span><span></span></div>
          <button type="button" class="home-orb-button" id="home-primary" data-action="home-primary"
            aria-label="${model.playing ? 'Parar o jogo' : model.ready ? 'Iniciar o jogo' : 'Configure a instalação para jogar'}"${!model.ready && !model.playing ? ' disabled' : ''}>
            ${pixelLogoSvg('home-logo-mark')}
            <span class="home-orb-label" id="home-orb-label">${primaryLabel}</span>
            <span class="home-orb-game">— GTA VI —</span>
            <span class="home-orb-arrow" aria-hidden="true">${model.playing ? icons.stop : model.shadersBusy ? icons.spark : icons.play}</span>
          </button>
          <div class="home-mode-switch" role="group" aria-label="Escolha a ação central">
            <button type="button" data-action="home-mode-play" aria-pressed="true">Jogar</button>
            <button type="button" data-action="home-mode-graphics" aria-pressed="false">Gráficos</button>
          </div>
        </section>

        <article class="home-card home-shader-card">
          <div class="home-shader-icon" aria-hidden="true">${icons.shaders}</div>
          <div class="home-card-copy">
            <span class="home-eyebrow">PREPARAÇÃO</span>
            <h2>Shaders</h2>
            <p>${escapeHtml(model.shaderDescription)}</p>
            <span class="home-state home-state-${model.shadersBusy ? 'busy' : model.ready ? 'ready' : 'setup'}">
              ${model.shadersBusy ? icons.spark : model.ready ? icons.check : icons.info}<span>${escapeHtml(model.shaderStatus)}</span>
            </span>
          </div>
          <span class="home-status-pip is-purple" aria-hidden="true"></span>
          <button type="button" class="home-card-link" data-process="shaders" aria-label="Preparar shaders">
            ${icons.settings}<span>${model.shadersBusy ? 'Ver preparação' : 'Preparar shaders'}</span>${icons.arrowRight}
          </button>
        </article>
      </div>

      <div class="home-bottom-row">
        <button type="button" class="home-about-card" data-tab="Info">
          <span class="home-about-icon">${icons.info}</span>
          <span class="home-about-copy"><strong>Sobre o Pixeladão</strong><span>Launcher de PC com foco em desempenho e controle.</span><small>Feito com <b>♥</b> por Pixeladão.</small></span>
          <span class="home-about-arrow">${icons.arrowRight}</span>
        </button>
        <button type="button" class="home-status-card home-tone-${model.tone}" data-tab="${model.tone === 'ready' ? 'Play' : model.tone === 'setup' ? 'Settings' : model.tone === 'warn' ? 'Runtimes' : 'Console'}">
          <span class="home-status-bolt">${stateIcon(model.tone)}</span>
          <span class="home-status-copy"><strong>Status do launcher</strong><span>${escapeHtml(model.status)}</span><small>${escapeHtml(model.statusDetail)}</small></span>
          <span class="home-status-check">${model.tone === 'ready' ? icons.check : model.tone === 'busy' ? icons.spark : stateIcon(model.tone)}</span>
        </button>
      </div>
      <div class="home-meta" aria-label="Resumo do sistema">
        <span>${escapeHtml(model.gpu || 'GPU não detectada')}</span><i aria-hidden="true"></i><span>${escapeHtml(model.runtimeSummary)}</span><i aria-hidden="true"></i><span>Pixeladão v${escapeHtml(model.appVersion)}</span>
      </div>
      <details class="home-quick-disclosure">
        <summary>Configurações rápidas de gráficos</summary>
        <div class="home-quick-content">${model.quickSettingsMarkup}</div>
      </details>
    </section>`
}
