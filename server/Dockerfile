FROM node:22-alpine AS builder
WORKDIR /app

COPY package.json ./
COPY shared/package.json ./shared/
COPY server/package.json ./server/
COPY client/package.json ./client/
COPY desktop/package.json ./desktop/

RUN npm install --workspace=@starfront/shared --workspace=@starfront/server

COPY shared ./shared
COPY server ./server

RUN npm run build --workspace=@starfront/shared && npm run build --workspace=@starfront/server

FROM node:22-alpine
WORKDIR /app
ENV NODE_ENV=production
ENV PORT=3001
ENV HOST=0.0.0.0
ENV DB_PATH=/app/data/starfront.sqlite

COPY --from=builder /app/package.json ./
COPY --from=builder /app/node_modules ./node_modules
COPY --from=builder /app/shared/package.json ./shared/
COPY --from=builder /app/shared/dist ./shared/dist
COPY --from=builder /app/server/package.json ./server/
COPY --from=builder /app/server/dist ./server/dist

RUN mkdir -p /app/data
VOLUME ["/app/data"]
EXPOSE 3001

CMD ["node", "server/dist/index.js"]
