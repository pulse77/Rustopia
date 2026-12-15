
/* SinPulseByCustomTimerMS(int, unsigned int) */

float SinPulseByCustomTimerMS(int param_1,uint param_2)

{
  uint uVar1;
  double dVar2;
  
  uVar1 = 0;
  if (param_1 != 0) {
    uVar1 = param_2 / (uint)param_1;
  }
  dVar2 = (double)((float)(int)(param_2 - uVar1 * param_1) / (float)param_1) * 3.141592653589793;
  dVar2 = sin(dVar2 + dVar2);
  return (float)dVar2;
}

