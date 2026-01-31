# Function definitions and calls

def greet(name):
    message = "Hello, " + name + "!"
    return message

def add(a, b):
    return a + b

def factorial(n):
    if n <= 1:
        return 1
    else:
        return n * factorial(n - 1)

# Test functions
print(greet("World"))
print("5 + 3 =", add(5, 3))
print("Factorial of 5:", factorial(5))

# Lambda functions
double = lambda x: x * 2
print("Double of 7:", double(7))

# Higher-order function
def apply_twice(func, value):
    return func(func(value))

print("Apply double twice to 3:", apply_twice(double, 3))
