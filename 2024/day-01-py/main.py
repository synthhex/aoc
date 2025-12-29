f = open('input.txt', 'r')

list1 = []
list2 = []

for line in f:
    numbers = line.split()
    left = numbers[0]
    right = numbers[1]
    