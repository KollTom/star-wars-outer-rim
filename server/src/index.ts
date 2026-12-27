import { createGameServer } from './app.js';

const port = Number(process.env.PORT || 3001);
const host = process.env.HOST || '0.0.0.0';
const dbPath = process.env.DB_PATH || './data/starfront.sqlite';
const serverName = process.env.SERVER_NAME || 'Star Wars: Outer Rim Dedicated Server';

createGameServer({ port, host, dbPath, serverName })
  .then((running) => {
    console.log(`[STAR WARS: OUTER RIM SERVER] "${serverName}" listening on http://${host}:${running.port}`);
    console.log(`[STAR WARS: OUTER RIM SERVER] WebSocket endpoint: ws://${host}:${running.port}/ws`);
    console.log(`[STAR WARS: OUTER RIM SERVER] SQLite database: ${dbPath}`);

    const shutdown = async () => {
      console.log('\n[STARFRONT SERVER] Shutting down cleanly...');
      await running.close();
      process.exit(0);
    };
    process.on('SIGINT', shutdown);
    process.on('SIGTERM', shutdown);
  })
  .catch((err) => {
    console.error('[STARFRONT SERVER] Failed to start:', err);
    process.exit(1);
  });
