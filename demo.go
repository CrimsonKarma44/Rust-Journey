package main

import "fmt"

type Box[T any] struct {
	loc *T
}

func (b Box[T]) new(item T) Box[T] {
	return Box[T]{
		loc: &item,
	}
}

func (b *Box[T]) Deref() *T {
	return b.loc
}

func main() {
	box := Box[int]{}.new(42)
	fmt.Println(*box.Deref())
}