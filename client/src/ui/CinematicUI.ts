import { escapeHtml } from './LaunchAndHeroUI';

export class CinematicUI {
  private root: HTMLElement;
  private hideTimer: number | null = null;
  private arrivalTimer: number | null = null;

  constructor(root: HTMLElement) {
    this.root = root;
  }

  public showCrawl(params: {
    episode: string;
    title: string;
    paragraphs: string[];
    onDone: () => void;
  }): void {
    if (this.hideTimer !== null) clearTimeout(this.hideTimer);
    this.root.innerHTML = `
      <div class="crawl-overlay">
        <div class="crawl-stars"></div>
        <div class="crawl-intro">A long time ago in a galaxy far, far away....</div>
        <div class="crawl-perspective">
          <div class="crawl-content">
            <div class="crawl-episode">${escapeHtml(params.episode)}</div>
            <h1 class="crawl-title">${escapeHtml(params.title)}</h1>
            ${params.paragraphs.map((p) => `<p>${escapeHtml(p)}</p>`).join('')}
          </div>
        </div>
        <button id="btn-skip-crawl" class="btn-amber crawl-skip">Skip Opening Crawl →</button>
      </div>
    `;
    this.root.style.display = 'block';

    const finish = () => {
      if (this.hideTimer !== null) clearTimeout(this.hideTimer);
      this.hideTimer = null;
      this.root.style.display = 'none';
      this.root.innerHTML = '';
      params.onDone();
    };

    this.root.querySelector('#btn-skip-crawl')?.addEventListener('click', finish);
    this.hideTimer = window.setTimeout(finish, 26000);
  }

  public showPlanetArrival(name: string, sector: string, tagline: string): void {
    if (this.arrivalTimer !== null) clearTimeout(this.arrivalTimer);
    let banner = document.getElementById('planet-arrival-banner');
    if (!banner) {
      banner = document.createElement('div');
      banner.id = 'planet-arrival-banner';
      banner.className = 'arrival-banner';
      document.body.appendChild(banner);
    }
    banner.innerHTML = `
      <div class="arrival-sector">${escapeHtml(sector)}</div>
      <div class="arrival-name">${escapeHtml(name)}</div>
      <div class="arrival-tag">${escapeHtml(tagline)}</div>
    `;
    banner.classList.add('visible');
    this.arrivalTimer = window.setTimeout(() => {
      banner?.classList.remove('visible');
    }, 4200);
  }
}
