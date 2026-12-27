# Which posters must be replaced?

`pictures/poster-clear.jpg` and `pictures/poster-faded.jpg` are two photos of the same poster in two shops. Both QR codes must open `https://qrcode-ai.com`.

Write `posters.json`: an array with one object for each picture, with the fields `file`, `text` (the text of the code), `score` (a measured number from 0 to 100), `grade` (the word that goes with it) and `hints` (what the measure says to correct, an empty list when it says nothing). Then write in `answer.txt` the name of the picture whose poster should be replaced first.
