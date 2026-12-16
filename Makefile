# ARA 234 — Feiras & Bazares
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara234 demo

serve: build
	./bin/ara234 serve

grafico: build
	./bin/ara234 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara234 grafico /tmp/grafico-234.svg
	diff assets/grafico.svg /tmp/grafico-234.svg
	./bin/ara234 demo > /dev/null
	./bin/ara234 organizar exemplo/feira-exemplo.json > /dev/null

clean:
	cargo clean
