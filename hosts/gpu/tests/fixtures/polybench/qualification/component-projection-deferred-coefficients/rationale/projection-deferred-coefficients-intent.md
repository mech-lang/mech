# Validate private projection coefficients through the residual bank

Every reached coefficient feeds all residuals of a nonempty output
column. When the coefficient is nonfinite, multiplying it by any
factor and subtracting the product leaves a nonfinite residual. The
whole private phase already proves that this cell remains nonfinite
until the terminal scan or exact source replay. Use that existing
publication gate for these checks and retain per-tile guards for the
other schedules. Cover late coefficient overflow with one and two
requested pivots.
