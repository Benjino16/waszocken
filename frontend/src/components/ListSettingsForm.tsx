import { Check } from "lucide-react";
import type { SubmitEvent } from "react";
import { Button } from "./Button";
import { ErrorBanner } from "./ErrorBanner";
import { Select } from "./Select";
import { TextInput } from "./TextInput";

interface Props {
  name: string;
  onNameChange: (name: string) => void;
  region: string;
  regions: { code: string; label: string }[];
  onRegionChange: (region: string) => void;
  regionChanged: boolean;
  error: string | null;
  saving: boolean;
  saved: boolean;
  canSubmit: boolean;
  onSubmit: (event: SubmitEvent<HTMLFormElement>) => void;
}

export function ListSettingsForm({
  name,
  onNameChange,
  region,
  regions,
  onRegionChange,
  regionChanged,
  error,
  saving,
  saved,
  canSubmit,
  onSubmit,
}: Props) {
  return (
    <form className="flex flex-col gap-3" onSubmit={onSubmit}>
      <TextInput
        id="settings-name"
        label="Name"
        value={name}
        onChange={(e) => onNameChange(e.target.value)}
        maxLength={100}
        required
      />
      <Select
        id="settings-region"
        label="Region for prices"
        value={region}
        onChange={(e) => onRegionChange(e.target.value)}
        options={regions.map((r) => ({ value: r.code, label: r.label }))}
      />
      {regionChanged && (
        <p className="text-sm text-muted">
          Prices will be reloaded in this region's currency; that takes a moment.
        </p>
      )}
      {error && <ErrorBanner message={error} />}
      <Button
        type="submit"
        variant={saved ? "secondary" : "primary"}
        loading={saving}
        disabled={!canSubmit && !saved}
        icon={saved ? <Check className="size-4 text-positive" /> : undefined}
        className="self-end"
      >
        {saved ? "Saved" : "Save"}
      </Button>
    </form>
  );
}
