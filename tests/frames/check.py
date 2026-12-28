"""Compare the screen samples from the 150% scale Settings button stress test."""
from pathlib import Path
import csv
for filename in sorted(Path(__file__).parent.glob('*.csv')):
    with filename.open() as f:
        rows=list(csv.DictReader(f))
    assert {int(r['clicks']) for r in rows}==set(range(7))
    points=['header','body','settings','lower','footer']
    black=[sum(r[k]=='000000' for r in rows) for k in points]
    print(filename.name, len(rows), dict(zip(points,black)))
    color=rows[0]['header']
    assert color in {'faf8f7','252528'}
    for i in range(7):
        group=[r for r in rows if int(r['clicks'])==i]
        assert (group[-1]['lower']==color)==bool(i%2), (filename,i)
    if filename.name.startswith('3.0.1-'):
        assert not any(black)
        assert all(r['header']==color for r in rows)
