export interface ChannelFeeRule {
  mdrBps: number;
  fixedFeeIdr: number;
  processingFeeIdr: number;
  vatBps: number;
  minAmountIdr: number;
}

export interface XenditFeeSchedule {
  qris: ChannelFeeRule;
  va: ChannelFeeRule;
  ewallet: ChannelFeeRule;
  retail: ChannelFeeRule;
  card: ChannelFeeRule;
  disbursementFeeIdr: number;
}

export const DEFAULT_XENDIT_FEE_SCHEDULE: XenditFeeSchedule = {
  qris: { mdrBps: 70, fixedFeeIdr: 0, processingFeeIdr: 4000, vatBps: 1100, minAmountIdr: 10000 },
  va: { mdrBps: 0, fixedFeeIdr: 9000, processingFeeIdr: 4000, vatBps: 1100, minAmountIdr: 20000 },
  ewallet: {
    mdrBps: 300,
    fixedFeeIdr: 0,
    processingFeeIdr: 4000,
    vatBps: 1100,
    minAmountIdr: 10000,
  },
  retail: {
    mdrBps: 0,
    fixedFeeIdr: 9000,
    processingFeeIdr: 4000,
    vatBps: 1100,
    minAmountIdr: 20000,
  },
  card: {
    mdrBps: 290,
    fixedFeeIdr: 2000,
    processingFeeIdr: 4000,
    vatBps: 1100,
    minAmountIdr: 20000,
  },
  disbursementFeeIdr: 2775,
};
