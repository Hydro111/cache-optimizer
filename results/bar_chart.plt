# Modified from gnuplot demos (https://gnuplot.sourceforge.net/demo_5.4/boxes3d.html)
#
# set terminal pngcairo  transparent enhanced font "arial,10" fontscale 1.0 size 1200, 800 
# set output 'boxes3d.5.png'
Z_ORIGIN = 0.0
set boxwidth 1.0 absolute
set boxdepth 1.0
set style fill   solid 1.00 border
set grid nopolar
set grid xtics nomxtics ytics nomytics ztics nomztics nortics nomrtics \
 nox2tics nomx2tics noy2tics nomy2tics nocbtics nomcbtics
set grid vertical layerdefault   lt 0 linecolor 0 linewidth 1.000,  lt 0 linecolor 0 linewidth 1.000
unset key
set wall z0  fc  rgb "slategrey"  fillstyle  transparent solid 0.50 border lt -1
unset parametric
set view 55, 335, 1, 1
set style data lines
set xyplane at Z_ORIGIN
set title "Hit Rate by BPS and Block Size (20,000 bits)"
set xlabel "Block Size (B)"
set ylabel "BPS" offset 4,0
set zlabel "Hit Rate" offset 0,0 rotate parallel
set xrange [ 2**-0.5 : 2**10.5 ] noreverse writeback
set x2range [ * : * ] noreverse writeback
set yrange [ 0.50000 : 8.50000 ] noreverse nowriteback
set y2range [ * : * ] noreverse writeback
set zrange [ Z_ORIGIN : * ] noreverse writeback
set cbrange [ * : * ] noreverse writeback
set rrange [ * : * ] noreverse writeback
set logscale x 2
set xtics out 0,2
set ytics out
set format x '2^{%L}'
set pm3d depthorder base
set pm3d interpolate 1,1 flush begin noftriangles border linewidth 1.000 dashtype solid corners2color mean
set colorbox vertical origin screen 0.9, 0.2 size screen 0.05, 0.6 front  noinvert bdefault
color_path(x) = int(0 + 255*x*x)*65536 + int(32)*256 + int(255 - 255*x*x)*1 
#color_path(x) = (128 + 127*x)*65536 
ti(col) = sprintf("%d",col)
NO_ANIMATION = 1
## Last datafile plotted: "sim_large.csv"
splot for [col=2:9] 'sim_large.csv' using 1:(col-1):(column(col)):(color_path((column(col) - Z_ORIGIN) / (1 - Z_ORIGIN)))       with boxes fc rgb variable
