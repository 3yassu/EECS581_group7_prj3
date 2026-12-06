.PHONY: build run clean dev lint

all: run

build:
	docker compose build --no-cache

run: build
	cd server && cargo run

clean:
	rm -rf frontend/dist
	cd server && cargo clean

dev:
	npm --prefix frontend run dev

lint:
	npm --prefix frontend run lint