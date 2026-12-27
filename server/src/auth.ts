import crypto from 'node:crypto';
import type { AccountRow, GameDatabase } from './db.js';

export function hashPassword(password: string): string {
  const salt = crypto.randomBytes(16).toString('hex');
  const hash = crypto.scryptSync(password, salt, 64).toString('hex');
  return `${salt}:${hash}`;
}

export function verifyPassword(password: string, stored: string): boolean {
  const [salt, expectedHex] = stored.split(':');
  if (!salt || !expectedHex) return false;
  const derived = crypto.scryptSync(password, salt, 64);
  const expected = Buffer.from(expectedHex, 'hex');
  if (derived.length !== expected.length) return false;
  return crypto.timingSafeEqual(derived, expected);
}

export function generateToken(): string {
  return crypto.randomBytes(32).toString('base64url');
}

export function extractBearerToken(authHeader: string | undefined): string | null {
  if (!authHeader) return null;
  if (authHeader.startsWith('Bearer ')) {
    return authHeader.slice(7).trim() || null;
  }
  return authHeader.trim() || null;
}

export function requireAuth(db: GameDatabase, authHeader: string | undefined): AccountRow | null {
  const token = extractBearerToken(authHeader);
  if (!token) return null;
  return db.getSessionAccount(token);
}
