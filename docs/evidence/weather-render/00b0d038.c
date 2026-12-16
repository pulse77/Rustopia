/* Background_Customizable::Update() */

void __thiscall Background_Customizable::Update(Background_Customizable *this)

{
  long lVar1;
  long lVar2;
  long lVar3;

                    /* catch() { ... } // from try @ 00b0c670 with catch @ 00b0d044 */
                    /* catch() { ... } // from try @ 00b0c680 with catch @ 00b0d04c */
  lVar1 = *(long *)(this + 0x220);
                    /* catch() { ... } // from try @ 00b0c690 with catch @ 00b0d054 */
                    /* catch() { ... } // from try @ 00b0c6cc with catch @ 00b0d05c */
                    /* catch() { ... } // from try @ 00b0c6d4 with catch @ 00b0d064 */
  if (0 < (int)((ulong)(*(long *)(this + 0x228) - lVar1) >> 3) * -0x1ecc07b3) {
    lVar2 = 0;
    lVar3 = 0;
    do {
      RenderObject::Update((RenderObject *)(lVar1 + lVar2));
      lVar1 = *(long *)(this + 0x220);
      lVar3 = lVar3 + 1;
      lVar2 = lVar2 + 0x428;
    } while (lVar3 < (int)((ulong)(*(long *)(this + 0x228) - lVar1) >> 3) * -0x1ecc07b3);
  }
  lVar1 = *(long *)(this + 0x238);
  if (0 < (int)((ulong)(*(long *)(this + 0x240) - lVar1) >> 3) * -0x1ecc07b3) {
    lVar2 = 0;
    lVar3 = 0;
    do {
                    /* catch() { ... } // from try @ 00b0c7d0 with catch @ 00b0d0d4 */
      RenderObject::Update((RenderObject *)(lVar1 + lVar2));
      lVar1 = *(long *)(this + 0x238);
      lVar3 = lVar3 + 1;
      lVar2 = lVar2 + 0x428;
    } while (lVar3 < (int)((ulong)(*(long *)(this + 0x240) - lVar1) >> 3) * -0x1ecc07b3);
  }
  lVar1 = *(long *)(this + 0x250);
                    /* catch() { ... } // from try @ 00b0c828 with catch @ 00b0d104 */
                    /* catch() { ... } // from try @ 00b0c844 with catch @ 00b0d108 */
                    /* catch() { ... } // from try @ 00b0c850 with catch @ 00b0d110 */
                    /* catch() { ... } // from try @ 00b0c860 with catch @ 00b0d118 */
  if (0 < (int)((ulong)(*(long *)(this + 600) - lVar1) >> 3) * -0x1ecc07b3) {
    lVar2 = 0;
    lVar3 = 0;
    do {
      RenderObject::Update((RenderObject *)(lVar1 + lVar2));
      lVar1 = *(long *)(this + 0x250);
      lVar3 = lVar3 + 1;
      lVar2 = lVar2 + 0x428;
                    /* catch() { ... } // from try @ 00b0c868 with catch @ 00b0d148 */
                    /* catch() { ... } // from try @ 00b0c984 with catch @ 00b0d150 */
    } while (lVar3 < (int)((ulong)(*(long *)(this + 600) - lVar1) >> 3) * -0x1ecc07b3);
  }
                    /* catch() { ... } // from try @ 00b0c894 with catch @ 00b0d158 */
  return;
}
