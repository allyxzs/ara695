# ARA 695 — Automações de Saúde
.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara695 demo
serve: build
	./bin/ara695 serve
grafico: build
	./bin/ara695 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara695 demo > /dev/null
	./bin/ara695 hoje exemplo/lembretes.json > /dev/null
	./bin/ara695 grafico /tmp/grafico-695.svg
	diff assets/grafico.svg /tmp/grafico-695.svg
clean:
	cargo clean
