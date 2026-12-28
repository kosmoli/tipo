(let ((h (new-handle)))
  (with-borrow h b
    (read b)))
