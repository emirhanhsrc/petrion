export default function Segmented({ label, options, value, onChange, disabled }) {
  return (
    <div className="segmented" role="radiogroup" aria-label={label}>
      {options.map((option) => (
        <button key={option.id} type="button" role="radio" aria-checked={value === option.id}
          disabled={disabled} onClick={() => value !== option.id && onChange(option.id)}>
          {option.label}
        </button>
      ))}
    </div>
  );
}
