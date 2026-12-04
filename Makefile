.PHONY: accept accept-ci

accept:
	scripts/acceptance/run-all.sh

accept-ci:
	scripts/acceptance/run-ci.sh
