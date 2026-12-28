(let ((outer (new-handle)))
  (let ((inner (new-handle)))
    (begin
      (delete inner)
      (move outer))))
