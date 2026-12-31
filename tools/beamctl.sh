#!/bin/bash
cd /home/ubuntu/repos/gd-runtime
case "$1" in
  stop)
    for p in $(ps -eo pid,comm | awk '$2=="python3" {print $1}'); do
      tr '\0' ' ' < /proc/$p/cmdline 2>/dev/null | grep -q "beam_thread.py.*$2" && kill $p 2>/dev/null
    done
    echo stopped;;
  start)
    echo '{"presses":[]}' > "tools/$3"
    nohup python3 -u tools/beam_thread.py "fixtures/official/$2" "tools/$3" 500 > "/tmp/$4" 2>&1 &
    echo started;;
esac
