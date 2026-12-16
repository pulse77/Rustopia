/* TreasureHaze::Update(float) */

void __thiscall TreasureHaze::Update(TreasureHaze *this,float param_1)

{
  TreasureHaze *pTVar1;
  TreasureHaze *pTVar2;
  float fVar3;
  float fVar4;

  if (this[0x32] != (TreasureHaze)0x0) {
    fVar3 = *(float *)(this + 0x28);
    *(float *)(this + 0x28) = fVar3 - param_1;
    if (fVar3 - param_1 <= 0.0) {
      fVar3 = *(float *)(this + 0xc) + param_1 * -0.25;
      *(float *)(this + 0xc) = fVar3;
      if (fVar3 <= *(float *)(this + 0x10)) {
        Init(this,*(Background_Treasure **)(this + 0x38),false,*(int *)(this + 0x34));
      }
    }
    else {
      fVar4 = *(float *)(this + 0xc);
      fVar3 = *(float *)(this + 0x14);
      if (fVar4 < fVar3) {
        fVar4 = param_1 * 0.25 + fVar4;
        *(float *)(this + 0xc) = fVar4;
      }
      if (fVar3 < fVar4) {
        *(float *)(this + 0xc) = fVar3;
      }
    }
    pTVar1 = this + 0x20;
    *(float *)(this + 0x18) = *(float *)(this + 0x18) + *(float *)pTVar1 * param_1;
    pTVar2 = this + 0x24;
    *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + *(float *)pTVar2 * param_1;
    fVar3 = (float)RandomRangeFloat(-param_1,param_1);
    *(float *)pTVar1 = fVar3 + *(float *)pTVar1;
    fVar3 = (float)RandomRangeFloat(-param_1,param_1);
    *(float *)pTVar2 = fVar3 + *(float *)pTVar2;
    ForceRange((float *)pTVar1,-50.0,50.0);
    ForceRange((float *)pTVar2,-10.0,10.0);
    fVar3 = *(float *)(*(Background_Treasure **)(this + 0x38) + 0x24);
    if ((fVar3 < *(float *)(this + 0x1c)) || (*(float *)(this + 0x1c) < fVar3 * -0.25)) {
      Init(this,*(Background_Treasure **)(this + 0x38),false,*(int *)(this + 0x34));
      return;
    }
  }
  return;
}
