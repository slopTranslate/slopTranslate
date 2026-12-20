#!/bin/zsh
# ras.sh in.svg out.png W H
d=$(mktemp -d /tmp/claude-501/s/060021524849/scratchpad/logo/r.XXXX)
echo "<html><body style='margin:0;background:transparent'><img src='file://$PWD/$1' style='display:block;width:$3px;height:$4px'></body></html>" > $d/p.html
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless --disable-gpu --hide-scrollbars --default-background-color=00000000 --force-device-scale-factor=1 --window-size=$3,$4 --screenshot=$PWD/$2 file://$d/p.html 2>/dev/null
rm -rf $d
