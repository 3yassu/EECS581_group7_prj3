# Group 7 Project 3  - Hey Chef hands-free cooking website

Project artifacts [Google Drive link](https://drive.google.com/drive/folders/1pv2tBXs6kbvVta9-49gWB26nr5Gy1zHN)

## Live demo and features

Live demo is at [heychefdemo.com](https://heychefdemo.com)

- Voice control: say "Hey Chef," then a command within 6 seconds on a recipe page to control the cookbook hands-free  
- Importing recipes from certain URLS
- Step-by-step cooking view  
- Read steps aloud with browser test-to-speech  
- Per-step timers  
- Ingredients and info panel  
- Ability to create your own recipes  
- Cookbook recipes save in your browser  

### Voice commands
 
Say "Hey Chef" first, then one of:
 
| Area | Commands |
| --- | --- |
| Steps | `next`, `back`, `repeat` |
| Read aloud | `read step`, `stop reading` |
| Ingredients | `show ingredients`, `open ingredients`, `close ingredients` |
| Timer | `start timer`, `pause timer`, `restart timer`, `end timer`, `stop timer` |
| Info panel | `show info`, `open info`, `close info` |


## Installation and Running

### Running with Docker (easier, works on Linux, MacOS, and Windows)

Requires Docker with Compose v2. 

```bash
git clone https://github.com/3yassu/EECS581_group7_prj3
cd EECS581_group7_prj3
# Make sure to run this from repository root
docker compose up --build
```

Then open <http://localhost:8080>.  
The first build compiles the Rust server in release mode and takes a few minutes.

### Running locally 

You need:
 
| Tool | Version | Why |
| --- | --- | --- |
| Node.js + npm | 22.12 or newer (the Dockerfile uses 24) | builds the frontend |
| Rust (via [rustup](https://rustup.rs)) | 1.85 or newer | the server uses the 2024 edition |
| GNU make | any | the Makefile shortcuts (Linux, macOS, or WSL on Windows) |
| Docker | any | only if you want the scraper (see below) |

After downloading all of the tools, run:  

```bash
git clone https://github.com/3yassu/EECS581_group7_prj3
cd EECS581_group7_prj3
make run
```
 
Open <http://localhost:8080>.
 
The recipe scraper talks to a Selenium WebDriver server at
`http://localhost:4444`.  
To start one:
 
```bash
docker run --rm -p 4444:4444 --shm-size=2g selenium/standalone-chromium
```
 
### Make targets
 
| Command | What it does |
| --- | --- |
| `make run` | build the frontend, then run the server on port 8080 |
| `make build` | build the frontend into `frontend/dist` |
| `make install` | updates npm packages |
| `make dev` | frontend dev server with hot reload (<http://localhost:5173>); the API is not proxied, so the server-backed features won't work here |
| `make lint` | run ESLint on the frontend |
| `make clean` | delete `frontend/dist` and the Rust build output |
| `docker-build` | builds docker image |
| `docker-rebuild` | builds docker image without using cache |
| `docker-up` | builds cache if needed, then starts on <http://localhost:8080>.  |
| `docker-down` | stops and removes container |

## Project layout
 
```
frontend/   React + TypeScript + Vite + Tailwind app
server/     Rust server: serves the built frontend and the API (rate limited)
scraper/    Rust library that scrapes recipes with Selenium WebDriver
Dockerfile  multi-stage build: frontend, then server, then a slim runtime image
compose.yaml  app + Selenium containers
```

