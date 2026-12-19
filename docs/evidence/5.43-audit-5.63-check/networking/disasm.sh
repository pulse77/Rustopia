# Usage: GT563_ANALYSIS_BIN=<path to Growtopia-5.63-runtime-*.analysis.bin> ./disasm.sh <start> <stop>
objdump -d -M intel --no-show-raw-insn --start-address=$1 --stop-address=$2 "$GT563_ANALYSIS_BIN" 2>/dev/null | tail -n +7
