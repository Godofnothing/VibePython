# Different types of loops

# While loop
print("While loop - countdown:")
count = 5
while count > 0:
    print(count)
    count = count - 1
print("Blast off!")

# For loop with range
print("\nFor loop - squares:")
for i in range(1, 6):
    square = i * i
    print(i, "squared is", square)

# For loop with list
print("\nFor loop - list iteration:")
fruits = ["apple", "banana", "cherry"]
for fruit in fruits:
    print("I like", fruit)

# Nested loops
print("\nNested loops - multiplication table:")
for i in range(1, 4):
    for j in range(1, 4):
        product = i * j
        print(i, "*", j, "=", product)
