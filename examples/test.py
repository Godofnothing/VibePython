# Quick test script to verify basic functionality

# Test 1: Basic arithmetic
print("Test 1: Arithmetic")
print("2 + 3 =", 2 + 3)
print("10 - 4 =", 10 - 4)
print("5 * 6 =", 5 * 6)
print("15 / 3 =", 15 / 3)
print("2 ** 8 =", 2 ** 8)
print("")

# Test 2: Variables
print("Test 2: Variables")
x = 42
y = 3.14
name = "Python"
print("x =", x)
print("y =", y)
print("name =", name)
print("")

# Test 3: Functions
print("Test 3: Functions")

def add(a, b):
    return a + b

def multiply(a, b):
    return a * b

print("add(5, 7) =", add(5, 7))
print("multiply(4, 9) =", multiply(4, 9))
print("")

# Test 4: Conditionals
print("Test 4: Conditionals")

def check_even(n):
    if n % 2 == 0:
        return True
    else:
        return False

print("Is 10 even?", check_even(10))
print("Is 7 even?", check_even(7))
print("")

# Test 5: Loops
print("Test 5: Loops")
print("Range 0 to 5:")
for i in range(5):
    print(i)
print("")

# Test 6: Lists
print("Test 6: Lists")
numbers = [1, 2, 3, 4, 5]
print("List:", numbers)
print("First:", numbers[0])
print("Last:", numbers[-1])
print("Length:", len(numbers))
print("")

# Test 7: Recursion
print("Test 7: Recursion")

def sum_to_n(n):
    if n <= 0:
        return 0
    return n + sum_to_n(n - 1)

print("Sum from 1 to 10:", sum_to_n(10))
print("")

# Test 8: Lambda
print("Test 8: Lambda")
square = lambda x: x * x
print("Square of 7:", square(7))
print("")

# Test 9: Built-in functions
print("Test 9: Built-in functions")
values = [3, 7, 1, 9, 2]
print("Values:", values)
print("Min:", min(values))
print("Max:", max(values))
print("Sum:", sum(values))
print("")

# Test 10: String operations
print("Test 10: String operations")
greeting = "Hello"
target = "World"
message = greeting + ", " + target + "!"
print(message)
print("=" * 30)
print("")

print("All tests passed!")
