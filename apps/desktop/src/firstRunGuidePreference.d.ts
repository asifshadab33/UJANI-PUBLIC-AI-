type StorageReader = Pick<Storage, "getItem">;
type StorageWriter = Pick<Storage, "setItem">;
type StorageRemover = Pick<Storage, "removeItem">;

export declare const FIRST_RUN_GUIDE_STORAGE_KEY: string;
export declare function shouldShowFirstRunGuide(storage?: StorageReader | null): boolean;
export declare function dismissFirstRunGuide(storage?: StorageWriter | null): boolean;
export declare function reopenFirstRunGuide(storage?: StorageRemover | null): boolean;
