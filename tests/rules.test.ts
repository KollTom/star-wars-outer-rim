import { describe, expect, it } from 'vitest';
import {
  PLANET_LIST,
  addForceXp,
  computeCraftingCost,
  computeDamage,
  computeShipStats,
  craftArmor,
  craftMiniDroid,
  craftWeapon,
  createNewHero,
  getForceUnlocks,
  mergeHeroSync,
  resetMissionSubSteps,
  validateHeroLock,
} from '../shared/src/index.js';

describe('Shared Star Wars: Outer Rim Rules (v2)', () => {
  it('provides 8 Star Wars planets with multiple living settlements and tiered artisans', () => {
    expect(PLANET_LIST).toHaveLength(8);
    for (const p of PLANET_LIST) {
      expect(p.worldRadius).toBe(300);
      expect(p.settlements.length).toBeGreaterThanOrEqual(2);
    }
    const mandalore = PLANET_LIST.find((p) => p.id === 'mandalore')!;
    expect(mandalore.settlements.some((s) => s.tier === 3)).toBe(true);
  });

  it('creates multiple independent locked heroes with origin stories and starter gear', () => {
    const h1 = createNewHero({
      accountId: 'acc_1',
      name: 'Aria Sol',
      archetype: 'jedi_survivor',
      species: 'twilek',
      primaryColor: '#38bdf8',
    });
    const h2 = createNewHero({
      accountId: 'acc_1',
      name: 'Bolt-9',
      archetype: 'rebel_slicer',
      species: 'droid',
      primaryColor: '#52ff9c',
    });

    expect(h1.id).not.toBe(h2.id);
    expect(h1.forceAwakened).toBe(true);
    expect(h1.identity.originStory.length).toBeGreaterThan(40);
    expect(h2.techLevel).toBe(3);
    expect(h2.droids.length).toBe(1);
    expect(h2.helmets[0].style).toBe('holo_glasses');

    expect(validateHeroLock(h1, structuredClone(h1)).ok).toBe(true);

    const tampered = structuredClone(h1);
    (tampered.identity as { archetype: string }).archetype = 'mandalorian_hunter';
    expect(validateHeroLock(h1, tampered).ok).toBe(false);

    const tamperedSpecies = structuredClone(h1);
    (tamperedSpecies.identity as { species: string }).species = 'wookiee';
    expect(validateHeroLock(h1, tamperedSpecies).ok).toBe(false);
  });

  it('crafts custom weapons, Beskar armor (with Master Forge bonus), and custom Mini-Droids', () => {
    const base = { durasteel: 20, scrap: 20, microchip: 4 };
    const jediCost = computeCraftingCost(base, 1, 'jedi_survivor');
    const slicerCost = computeCraftingCost(base, 3, 'rebel_slicer');
    expect(slicerCost.durasteel!).toBeLessThan(jediCost.durasteel!);

    const parts = {
      receiverOrHilt: 'rec_carbine',
      barrelOrEmitter: 'bar_long',
      coreOrCrystal: 'core_plasma',
      opticOrLens: 'opt_thermal',
    };
    const wJedi = craftWeapon('blaster', 'A', parts, 1, 'jedi_survivor').weapon;
    const wSlicer = craftWeapon('blaster', 'T', parts, 3, 'rebel_slicer', undefined, 3).weapon;
    expect(wSlicer.stats.damage).toBeGreaterThan(wJedi.stats.damage);

    const stdArmor = craftArmor({
      name: 'Standard', material: 'beskar', primaryColor: '#888', accentColor: '#fa0',
      hasPauldrons: true, hasCape: true, capeColor: '#222', techLevel: 2, archetype: 'mandalorian_hunter', forgeTier: 1,
    }).armor;
    const masterArmor = craftArmor({
      name: 'Mandalore Master', material: 'beskar', primaryColor: '#888', accentColor: '#fa0',
      hasPauldrons: true, hasCape: true, capeColor: '#222', techLevel: 2, archetype: 'mandalorian_hunter', forgeTier: 3,
    }).armor;
    expect(masterArmor.armorBonus).toBeGreaterThan(stdArmor.armorBonus);

    const droid = craftMiniDroid({
      name: 'IG-Buddy', chassis: 'ig_micro', role: 'combat', primaryColor: '#cbd5e1', sensorColor: '#ff4757', techLevel: 3, archetype: 'rebel_slicer',
    }).droid;
    expect(droid.damage).toBeGreaterThan(30);
  });

  it('calculates weakspot critical damage, Force Leap unlock, and anti-strand mission sub-step reset', () => {
    const crit = computeDamage({ baseDamage: 30, isWeakspot: true, critMultiplier: 2.2 });
    expect(crit.isCrit).toBe(true);
    expect(crit.damage).toBe(66);

    const jedi = createNewHero({
      accountId: 'acc_1',
      name: 'Kael',
      archetype: 'jedi_survivor',
      species: 'human',
    });
    expect(getForceUnlocks(jedi.forceLevel, jedi.alignment).some((u) => u.id === 'force_leap')).toBe(false);
    const res = addForceXp(jedi, 450);
    expect(res.unlockedDoubleJump).toBe(true);
    expect(getForceUnlocks(jedi.forceLevel, jedi.alignment).some((u) => u.id === 'force_leap')).toBe(true);

    jedi.activeMissions.push({ missionId: 'mis_tatooine_raiders', progress: 2, target: 3, subStep: 2, acceptedAt: new Date().toISOString() });
    const resetCount = resetMissionSubSteps(jedi);
    expect(resetCount).toBe(1);
    expect(jedi.activeMissions[0].progress).toBe(0);
    expect(jedi.activeMissions[0].subStep).toBe(0);
  });

  it('merges offline progress cleanly including armors, droids, weapons, lore, and ship interior builds', () => {
    const serverHero = createNewHero({
      accountId: 'acc_1',
      name: 'Mira',
      archetype: 'corellian_smuggler',
      species: 'togruta',
    });
    const clientHero = structuredClone(serverHero);
    clientHero.revision = serverHero.revision + 3;
    clientHero.updatedAt = new Date(Date.now() + 60000).toISOString();
    clientHero.credits += 450;
    clientHero.level = 3;
    const offlineDroid = craftMiniDroid({
      name: 'BD-Sync', chassis: 'bd_explorer', role: 'miner', primaryColor: '#fff', sensorColor: '#38bdf8', techLevel: 2, archetype: 'corellian_smuggler',
    }).droid;
    clientHero.droids.push(offlineDroid);
    clientHero.unlockedLoreIds.push('lore_mustafar');
    clientHero.ownedShips[0].interiorBuilds.push({
      id: 'bld_ship_forge', ownerHeroId: clientHero.id, ownerName: clientHero.identity.name,
      planetId: 'tatooine', pieceId: 'armor_forge', x: 0, y: 1.05, z: 0, rotY: 0, scale: 1, color: '#6d3b2d',
      shipId: clientHero.ownedShips[0].id, createdAt: new Date().toISOString(), updatedAt: new Date().toISOString(),
    });
    clientHero.ownedShips[0].stats = computeShipStats(clientHero.ownedShips[0].modules);

    const { hero: merged, merged: changed } = mergeHeroSync(serverHero, clientHero);
    expect(changed).toBe(true);
    expect(merged.level).toBe(3);
    expect(merged.droids.some((d) => d.id === offlineDroid.id)).toBe(true);
    expect(merged.unlockedLoreIds).toContain('lore_mustafar');
    expect(merged.ownedShips[0].interiorBuilds).toHaveLength(1);
    expect(merged.identity.archetype).toBe('corellian_smuggler');
  });
});
