import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { DropZone } from "@/components/drop-zone";

describe("DropZone", () => {
  it("shows file names without exposing their full paths", () => {
    render(
      <DropZone
        droppedPaths={[
          "C:\\Users\\Alice\\照片 01.png",
          "C:\\Users\\Alice\\notes.txt",
        ]}
        isDragging={false}
        onClear={vi.fn()}
      />,
    );

    expect(screen.getByText("照片 01.png")).toBeInTheDocument();
    expect(screen.queryByText(/Users/)).not.toBeInTheDocument();
  });

  it("clears the current selection", () => {
    const onClear = vi.fn();
    render(
      <DropZone
        droppedPaths={["C:\\tmp\\notes.txt"]}
        isDragging={false}
        onClear={onClear}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "清除" }));

    expect(onClear).toHaveBeenCalledOnce();
  });
});
