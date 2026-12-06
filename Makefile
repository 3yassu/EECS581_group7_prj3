.PHONY: build run clean dev lint install

all: run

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