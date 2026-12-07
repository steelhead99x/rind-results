#!/bin/bash
# usage: prof.sh <mode time|perf|dwarf> <round> <bin> <name> <samples> <calls>
mode=$1; r=$2; bin=$3; name=$4; n=$5; calls=$6
out=~/q1206/out; mkdir -p $out
tag=$(echo ${name##*::} | tr ":" "_"); tag=$(echo $name | sed "s/.*.rs:://; s/::/__/g")
until awk "{exit !(\$1 < 1.5)}" /proc/loadavg; do sleep 20; done
load=$(cut -d" " -f1 /proc/loadavg)
feed() { for i in $(seq $n); do echo $calls; done; }
case $mode in
 time) feed | SWOLE_BENCH=$name SWOLE_TIME=1 taskset -c 14 $bin > $out/time-$tag-$r.txt 2>&1 ;;
 perf) feed | SWOLE_BENCH=$name SWOLE_TIME=1 taskset -c 14 perf record -q -e cycles:u -F 20000 -o $out/perf-$tag.data $bin > $out/perfrun-$tag.txt 2>&1 ;;
 dwarf) feed | SWOLE_BENCH=$name SWOLE_TIME=1 taskset -c 14 perf record -q -e cycles:u -F 1500 --call-graph dwarf,32768 -o $out/dwarf-$tag.data $bin > $out/dwarfrun-$tag.txt 2>&1 ;;
esac
echo "$mode $r $name rc=$? load=$load $(date +%T)"
