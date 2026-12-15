---
id: mathematics.calculus.introduction-to-differentiation
title: Introduction to Differentiation
subject: mathematics
topic: calculus
resource_type: notes
academic_level: undergraduate
author:
  name: JMC Academics
  type: editorial
status: published
language: en
tags:
  - derivatives
  - limits
description: What a derivative measures, how to compute simple ones, and why it matters.
order: 1
---

## The idea

The derivative of a function measures how quickly its output changes as its input changes.

> [!DEFINITION] The derivative
> For a function $f$, the derivative at $x$ is
> $$f'(x) = \lim_{h \to 0} \frac{f(x+h) - f(x)}{h}$$
> provided the limit exists.

## The power rule

> [!THEOREM] Power rule
> For any real number $n$, $\dfrac{d}{dx}x^n = n x^{n-1}$.

> [!EXAMPLE]
> Differentiate $f(x) = 3x^4$.
>
> By the power rule, $f'(x) = 3 \cdot 4x^{3} = 12x^3$.

> [!QUESTION]
> Differentiate $g(x) = 5x^2 + 7x$.

> [!SOLUTION]
> Differentiate each term: $g'(x) = 10x + 7$.

## Check your understanding

```quiz
id: diff-power-rule-1
type: single-choice
question: |
  What is $\frac{d}{dx}x^2$?
options:
  - $x$
  - $2x$
  - $x^2$
answer: 2
explanation: |
  Power rule: $\frac{d}{dx}x^n = nx^{n-1}$, so with $n = 2$ we get $2x$.
```
