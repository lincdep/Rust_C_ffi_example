#include <stdlib.h>
#include <stdio.h>

void handle_data(void *ptr) {
  if (ptr != NULL) {
    int *int_ptr = (int *)ptr; // cast to int 
    printf("From C: Handeling data: %d\n", *int_ptr);
  } else {
    printf("From C: Recived NULL pointer.\n");
  }
}

void *create_buffer() {
  int *buffer = (int *)malloc(sizeof(int)); // create an int sized buffer on the heap
  if (buffer != NULL) {
    *buffer = 92; // any value 
    printf("From C: Buffer created at %p with value %d\n", buffer, *buffer);
  }
  return (void *)buffer;
}

void free_memory(void *ptr) {
  if (ptr != NULL) {
    printf("From C: freeing the memory at %p\n", ptr);
    free(ptr);
  }
}

const char* get_ascii_string() {
  return "Hello, from C!";
}

void print_rust_msg(const char *rust_msg) {
  if (rust_msg != NULL) {
    printf("C recived rust str: %s\n", rust_msg);
  } else {
    printf("Recived NULL pointer from rust\n");
  }
}


// You can pass a struct by ref or by value.
// you should never pass a heap allocated object by value as the c code is not garunted to ever free the memory,
// thus loosing the saftey of rust. if you pass py ref rust keeps ownership and thus will manage the memory of that object.

typedef struct {
  const char* model;
  float price;
  unsigned int quantity;
} Order;

void print_order(const Order* order) {
  printf("Order: %s\n", order->model);
  printf("Price: $%.2f\n", order->price);
  printf("Quantity: %u\n", order->quantity);
  printf("Total: $%.2f\n", order->price * order->quantity);
}
