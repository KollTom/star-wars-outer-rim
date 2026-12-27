import { PLANETS, type HeroProfile } from '@starfront/shared';
import { escapeHtml } from './LaunchAndHeroUI';

export class HoloAiUI {
  private dialog: HTMLDialogElement;
  private history: { who: 'ai' | 'user'; text: string }[] = [
    {
      who: 'ai',
      text: 'Greetings, pilot. I am A.R.I.A.-7, your helmet-integrated Tactical Holo-AI. Ask me about planets, the best Armorsmiths, Force training, crafting machines, ships, or rescue options!',
    },
  ];

  constructor(dialog: HTMLDialogElement) {
    this.dialog = dialog;
    this.dialog.addEventListener('close', () => {
      this.dialog.returnValue = '';
    });
  }

  private answer(qRaw: string, hero: HeroProfile): string {
    const q = qRaw.toLowerCase();
    const planet = PLANETS[hero.planetId];

    if (q.includes('armor') || q.includes('beskar') || q.includes('smith')) {
      return `Multiple planets have Armorsmith Forges! For the highest quality, fly to Mandalore → The Great Beskar Forge (Tier 3 Master Armorsmith: +10% armor quality!) or Mustafar → Klegger Mining Foundry. You can also build your own Armorsmith Forge machine on your base or ship deck via [B] Build Mode!`;
    }
    if (q.includes('force') || q.includes('double jump') || q.includes('saber')) {
      const next = hero.forceLevel >= 3 ? 'Force Leap (Double Jump) is already UNLOCKED — press Space twice!' : `You are Force Lv ${hero.forceLevel}. Reach Force Lv 3 to unlock Force Leap (Double Jump)! Train at any Force Meditation Mat or deploy the Marksman-H Training Drone and hold RMB with your Lightsaber.`;
      return `${next} Try [U] or Middle-Click for Lightsaber Throw!`;
    }
    if (q.includes('droid') || q.includes('robot')) {
      return `Design your own custom Mini-Droid (BD-Explorer, R-Series Astromech, Viper Probe, or IG-Micro) at any Mini-Droid Fabricator [K → Mini-Droid]. Medic droids passively heal and auto-revive you solo; Miner droids auto-harvest crystals; Combat droids blast enemies!`;
    }
    if (q.includes('stuck') || q.includes('ship') || q.includes('strand') || q.includes('rescue') || q.includes('home')) {
      return `No free teleportation exists here — if stranded in multiplayer, open the Holo-Phone [P] and click "Broadcast Rescue Coordinates" so friends can fly to pick you up! In solo mode, press [Esc] → "Return Home" (resets enemy HP & active sub-mission steps, keeps ALL permanent progress).`;
    }
    if (q.includes('visor') || q.includes('map') || q.includes('mark') || q.includes('weak')) {
      return `Press [T] to cycle your Helmet / Holo-Glasses Visor (Standard → Tactical Weakspot → Recon). Press [F] aiming at any enemy to mark them with a diamond beacon visible to your whole squad! Press [N] for the full 600×600m sector map.`;
    }
    if (q.includes('planet') || q.includes('where') || q.includes('lore')) {
      return `You are currently on ${planet.name} (${planet.sector}). Settlements here: ${planet.settlements.map((s) => `${s.name} (T${s.tier})`).join(', ')}. ${planet.loreSummary}`;
    }
    return `Telemetry tip for ${hero.identity.name}: Press [K] for Weapons/Armor/Droids, [J] to customize your starship, [H] for the 8-planet Hyperspace Map, [B] to build on planets OR your ship deck, and [P] for Holo-Phone Voice Chat!`;
  }

  public open(hero: HeroProfile): void {
    this.render(hero);
    if (!this.dialog.open) this.dialog.showModal();
  }

  private render(hero: HeroProfile): void {
    this.dialog.innerHTML = `
      <div class="dlg-header">
        <h1 id="ai-title">A.R.I.A.-7 — Tactical Holo-AI Assistant</h1>
        <form method="dialog"><button class="dlg-close" value="close" autofocus>Close</button></form>
      </div>
      <div class="dlg-body">
        <div class="chat-log" style="max-height:240px; padding:12px; background:rgba(6,15,32,0.85); border:1px solid var(--border); gap:8px">
          ${this.history.map((h) => `
            <div style="color:${h.who === 'ai' ? '#9be7ff' : '#ffd166'}">
              <strong>${h.who === 'ai' ? 'A.R.I.A.-7:' : `${escapeHtml(hero.identity.name)}:`}</strong> ${escapeHtml(h.text)}
            </div>
          `).join('')}
        </div>
        <div class="row-wrap">
          <button class="js-q" data-q="Where is the best armorsmith?">Best Armorsmith?</button>
          <button class="js-q" data-q="How do I unlock Force double jump?">Force Double Jump?</button>
          <button class="js-q" data-q="How do mini droids work?">Mini-Droids?</button>
          <button class="js-q" data-q="I am stuck without my ship">Stranded Help</button>
          <button class="js-q" data-q="Tell me about this planet lore">Planet Lore</button>
        </div>
        <div class="row">
          <input id="ai-input" type="text" placeholder="Ask A.R.I.A.-7 anything about the galaxy..." style="flex:1" />
          <button id="btn-ai-send" class="btn-primary">Ask AI</button>
        </div>
      </div>
    `;

    const submit = (q: string) => {
      const clean = q.trim();
      if (!clean) return;
      this.history.push({ who: 'user', text: clean });
      this.history.push({ who: 'ai', text: this.answer(clean, hero) });
      this.render(hero);
    };

    this.dialog.querySelectorAll<HTMLButtonElement>('.js-q').forEach((b) => {
      b.onclick = () => submit(b.dataset.q || '');
    });
    this.dialog.querySelector('#btn-ai-send')?.addEventListener('click', () => {
      submit(this.dialog.querySelector<HTMLInputElement>('#ai-input')?.value || '');
    });
    this.dialog.querySelector<HTMLInputElement>('#ai-input')?.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') submit((e.target as HTMLInputElement).value);
    });
  }
}
