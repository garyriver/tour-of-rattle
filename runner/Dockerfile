# syntax=docker/dockerfile:1
FROM node:22-bookworm-slim AS web-builder

WORKDIR /app
RUN npm install -g pnpm@12
COPY package.json pnpm-workspace.yaml pnpm-lock.yaml tsconfig.json vite.config.ts index.html ./
COPY public ./public
COPY scripts ./scripts
COPY runner ./runner
COPY content ./content
COPY src ./src
COPY tests ./tests
RUN pnpm install --no-frozen-lockfile && pnpm build

FROM node:22-bookworm-slim AS runtime

LABEL org.opencontainers.image.source="https://github.com/garyriver/tour-of-rattle"
LABEL org.opencontainers.image.description="Interactive Tour of Rattle with live x86-64 Rattle 3237c1496 compiler & AnTT prover"
LABEL org.opencontainers.image.licenses="Apache-2.0"

RUN apt-get update && apt-get install -y --no-install-recommends \
    bash \
    binutils \
    bubblewrap \
    ca-certificates \
    curl \
    gcc \
    libc6-dev \
    zstd \
  && rm -rf /var/lib/apt/lists/*

RUN useradd -m -u 10001 -s /bin/bash runner

USER runner
WORKDIR /home/runner/app

ENV RATTLE_HOME=/home/runner/.rattle
ENV PATH="/home/runner/.rattle/bin:${PATH}"

RUN mkdir -p "$RATTLE_HOME" \
  && curl -fSL "https://github.com/mikamika06/rattleup/releases/download/rattle-3237c1496/rattle-x86_64-linux.tar.zst" -o /tmp/rattle.tar.zst \
  && echo "71fce15c5c67b74e81a5236d9e5d1a3018adb6ad7244cd82bafa6cd810b3d78f  /tmp/rattle.tar.zst" | sha256sum -c - \
  && zstd -dc /tmp/rattle.tar.zst | tar -xf - -C "$RATTLE_HOME" --strip-components=1 \
  && rm -f /tmp/rattle.tar.zst \
  && test -x "$RATTLE_HOME/bin/rattle-run"

COPY --chown=runner:runner --from=web-builder /app/package.json ./package.json
COPY --chown=runner:runner --from=web-builder /app/tsconfig.json ./tsconfig.json
COPY --chown=runner:runner --from=web-builder /app/node_modules ./node_modules
COPY --chown=runner:runner --from=web-builder /app/dist ./dist
COPY --chown=runner:runner runner ./runner
COPY --chown=runner:runner scripts/parse-rattle-output.ts ./scripts/parse-rattle-output.ts
COPY --chown=runner:runner src/types ./src/types

ENV PORT=8787
EXPOSE 8787

CMD ["./node_modules/.bin/tsx", "runner/server.ts"]
