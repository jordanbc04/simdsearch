import random

with open("file1.txt", "w") as file:
    for i in range(1, 500*1024*1024):
        file.write(chr(random.randrange(33, 127, 1))) 
