export function BrandMark() {
  return (
    <div className="brand__mark" aria-hidden="true">
      {Array.from({ length: 6 }, (_, index) => (
        <span key={index} />
      ))}
    </div>
  );
}
