
/* WARNING: Removing unreachable block (ram,0x00b002bc) */
/* Raindrop::Init(bool) */

void __thiscall Raindrop::Init(Raindrop *this,bool param_1)

{
  float fVar1;
  undefined4 uVar2;
  float local_74;
  float local_6c;
  float local_68;
  float local_60;
  float local_58;
  float local_50;
  
  GetScreenSize();
                    /* catch() { ... } // from try @ 00affa98 with catch @ 00b001f8 */
  GetScreenSize();
                    /* catch() { ... } // from try @ 00affaf4 with catch @ 00b001fc */
                    /* catch() { ... } // from try @ 00affb08 with catch @ 00b00200 */
  GetScreenSize();
  fVar1 = (float)RandomRangeFloat(local_50 * -0.5,local_58 + local_60 * 0.5);
  GetWorldRenderer();
  WorldCamera::GetCamWorldPos();
                    /* catch() { ... } // from try @ 00affb54 with catch @ 00b00238 */
                    /* catch() { ... } // from try @ 00affb68 with catch @ 00b0023c */
  *(float *)this = fVar1 + local_68 * *(float *)(this + 0xc);
  if (param_1) {
    GetScreenSize();
    fVar1 = local_6c * -0.25;
    local_74 = 0.0;
  }
  else {
    GetScreenSize();
                    /* catch() { ... } // from try @ 00affb90 with catch @ 00b00274 */
    fVar1 = 0.0;
  }
  uVar2 = RandomRangeFloat(fVar1,local_74);
  *(undefined4 *)(this + 4) = uVar2;
  fVar1 = (float)RandomRangeFloat(0.5,2.0);
  *(float *)(this + 8) = fVar1 * *(float *)(this + 0xc);
                    /* catch() { ... } // from try @ 00affc6c with catch @ 00b002b0 */
  return;
}

