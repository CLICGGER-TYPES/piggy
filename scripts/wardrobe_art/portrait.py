"""Hats, eyewear and small adornments registered to the piglet's slanted eye line."""
from accessories import CREAM, GOLD, INK, ROSE, dot, flower, group, line, path, rect, star


def head(key):
    if key == 'postman_cap':
        return (path('M39 48Q20 37 39 26L79 12Q93 8 109 13L139 25Q153 37 131 47Z',
                     '#639889','#466d68',2.5)
                +path('M41 40Q88 29 134 41L132 57Q84 49 40 58Z','#436f6b','#416260')
                +path('M38 49Q81 41 128 50Q111 64 76 65Q18 67 38 49','#54817c','#40625f')
                +line('M44 46Q86 37 128 46',GOLD,2.5)
                +rect(72,22,28,19,4,CREAM,'#d69956')+line('M74 25L86 34L98 25','#d69956',2))
    if key == 'fire_helmet':
        return (path('M37 49Q39 10 86 12Q130 7 139 47L150 56Q149 68 121 61Q75 52 24 63Q13 53 37 49',
                     '#e76554','#ba4c45',2.6)
                +path('M57 45Q60 5 85 7Q112 5 115 46','#f6845d','#c25047')
                +line('M36 49Q86 38 138 49',GOLD,5)
                +path('M69 26L86 19L103 26Q104 49 86 54Q69 49 69 26Z',GOLD,'#b15341')
                +path('M86 47Q74 42 82 33L84 37L89 27Q101 41 86 47','#db5745'))
    if key == 'straw_hat':
        return (group('rotate(-6 86 46)',
                path('M14 50C17 39 154 33 157 54C158 75 14 76 14 50','#f5d890','#c59254')
                +path('M37 49Q44 11 68 14Q87 19 104 14Q130 15 134 48Q98 64 37 49','#f2cd81','#c89452')
                +line('M49 33Q87 42 124 31M54 25Q87 33 120 24','#dfae68',2,'4 4')
                +line('M44 43Q85 57 129 44','#c97468',9)
                +line('M24 52Q65 77 149 54',CREAM,2,'4 4')
                +flower(124,44,1.35,CREAM,'#e49c4f')+flower(136,51,.8,ROSE)))
    if key == 'beret':
        return (group('rotate(-10 87 44)',
                rect(45,39,93,20,9,'#954c69','#86465b')
                +path('M26 36Q23 24 51 17Q76 9 113 19Q155 34 134 48Q83 41 51 51Q25 53 26 36',
                      '#c85f7b','#9e4561',2.4)
                +line('M76 17Q72 9 80 6','#9e4561',7)
                +line('M40 31Q51 22 65 22','#ed99a1',4)
                +line('M55 46Q87 37 122 43','#f5adb2',1.7,'3 4')+star(114,34,9,GOLD)))
    if key == 'beanie':
        return (path('M37 53Q40 9 90 13Q133 14 138 57Z','#d58483','#b86472')
                +line('M53 45Q58 23 78 16M79 45L87 15M111 45Q111 25 96 17','#ebaba1',4)
                +dot(90,13,11,CREAM,'#d99782')
                +rect(32,41,110,22,10,'#efaa97','#b86472')
                +''.join(line(f'M{x} 46v11','#cc777e',2) for x in range(43,137,9))
                +rect(104,44,21,18,4,CREAM)+star(115,53,7,'#c96768'))
    if key == 'crown':
        return (group('rotate(-7 85 45)',path('M50 58L40 17L65 34L83 7L102 34L126 17L118 58Q84 53 50 58',
                     GOLD,'#cd914c',2.7)+line('M51 51Q85 46 118 51',CREAM,3)
                +''.join(dot(x,y,5,'#ffedac','#cd914c') for x,y in [(41,18),(83,8),(126,18)])
                +dot(84,37,7,ROSE,'#bb735b')+dot(60,43,3,'#8dcdb8')+dot(108,43,3,'#8dcdb8')))
    if key == 'bow':
        return (group('rotate(-8 78 47)',
                path('M71 42Q19 -9 23 44Q23 87 75 54L83 55Q136 86 131 39Q128 -6 81 40Z',
                     '#f79eaf','#c36d86',2.5)+line('M42 39L67 47L46 55M112 35L92 46L111 52','#d17892',3)
                +line('M32 35Q34 22 49 29M119 29Q113 23 106 29','#ffe2d5',4)
                +rect(64,31,27,30,10,'#ec819c','#c36d86')+star(78,46,10,CREAM)))
    if key == 'cat_ears':
        return (line('M40 60Q91 19 140 52','#805b81',8)
                +path('M42 59Q29 6 43 9Q60 14 76 41Z M100 40Q127 2 136 9Q144 19 132 54Z',
                      '#a887ab','#735471',2.6)
                +path('M48 46L43 21L64 39Z M113 38L132 20L127 44Z','#f4b4bc')
                +star(125,47,9,GOLD))
    if key == 'frog_hood':
        return (path('M20 57C20 12 138 1 151 56Q154 75 133 66Q76 45 34 72Q19 76 20 57',
                     '#8fc29b','#60937f',2.5)
                +''.join(dot(x,y,19,'#91c69a','#60937f',2)+dot(x,y,13,CREAM)+dot(x,y,7,'#4f6963')
                         +dot(x-2,y-3,2.6,'white') for x,y in [(51,30),(116,24)])
                +line('M74 42Q83 50 94 40','#558a72',3)+dot(43,54,4,'#efab9e')+dot(124,47,4,'#efab9e'))
    if key == 'dream_halo':
        return (group('rotate(-8 86 26)',
                      '<ellipse cx="86" cy="28" rx="59" ry="15" fill="none" stroke="#e8b864" stroke-width="6"/>'
                      +'<ellipse cx="86" cy="27" rx="59" ry="15" fill="none" stroke="#fff0bf" stroke-width="2"/>'
                      +path('M35 42C18 41 21 22 34 25C37 8 60 9 62 25C78 21 83 43 67 43Z','#fff9f4','#c59ac6')
                      +star(123,38,13,GOLD,'#d28c83')+star(87,14,8,'#f4bfd0',n=4)))
    raise KeyError(key)


def face(key):
    if key == 'blush_hearts':
        heart = path('M0 3C-8 -6 -13 4 0 11C13 4 8 -6 0 3','#ec7586','#da6279',1.3)
        return group('translate(28 122)',heart)+group('translate(100 141)',heart)
    if key == 'star_bandaid':
        return group('rotate(16 88 92)',rect(70,85,35,14,6,'#ffe1ae','#c78e72')
                     +star(88,92,8,'#ef8e83')+dot(75,92,1.4,'#c78e72')+dot(101,92,1.4,'#c78e72'))
    if key == 'monocle':
        return (dot(105,123,15.5,'#fff8db25','#c98d4d',2.8)
                +line('M118 131Q137 164 110 166Q94 167 100 151','#c98d4d',2,'2 3')
                +dot(100,151,3.5,GOLD)+line('M95 117L101 112',CREAM,2))
    color = '#8e6655' if key == 'round_glasses' else '#564c62'
    design = line('M64 114Q78 109 92 120M36 108L27 102M119 126L131 122',color,2.8)
    for x,y in [(50,112),(105,123)]:
        if key == 'pixel_shades':
            design += group(f'translate({x} {y})',path('M-16 -11H16V7H11V12H-11V7H-16Z',INK)
                            +rect(-10,-7,5,5,0,CREAM)+rect(-5,-2,5,5,0,CREAM)+rect(0,-7,5,5,0,CREAM))
        elif key == 'round_glasses':
            design += dot(x,y,14.8,'none',color,2.6)+line(f'M{x-10} {y-6}l5 -4',CREAM,2)
        else:
            design += dot(x,y,14.5,'#53526b','#50485f',2.5)+line(f'M{x-8} {y-3}l6 -6','#9194b0',3)
    return design
