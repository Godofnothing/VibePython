# Fibonacci sequence calculator

def fibonacci(n):
    if n <= 1:
        return n
    else:
        return fibonacci(n - 1) + fibonacci(n - 2)

# Print first 10 Fibonacci numbers
print("First 10 Fibonacci numbers:")
for i in range(10):
    print(fibonacci(i))
