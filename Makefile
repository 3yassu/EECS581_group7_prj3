.PHONY: build run clean dev lint install docker-build docker-up docker-down docker-rebuild

all: build

# local 

install:
	npm --prefix frontend install

build: install
	npm --prefix frontend run build

run: build
	cd server && cargo run

clean:
	rm -rf frontend/dist
	cd server && cargo clean

dev:
	npm --prefix frontend run dev

lint:
	npm --prefix frontend run lint

# docker

docker-build:
	docker compose build

docker-rebuild:
	docker compose build --no-cache

docker-up:
	docker compose up --build

docker-down:
	docker compose down