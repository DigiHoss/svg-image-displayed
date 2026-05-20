#!/bin/bash

cargo run bin/main >log.svg
kitty +kitten icat log.svg
