// Client
//console.log("My address:", pg.wallet.publicKey.toString());
//const balance = await pg.connection.getBalance(pg.wallet.publicKey);
//console.log(`My balance: ${balance / web3.LAMPORTS_PER_SOL} SOL`);

import * as anchor from "@coral-xyz/anchor";

// conectar provider (wallet + rpc)
const provider = anchor.AnchorProvider.env();
anchor.setProvider(provider);

// cargar programa
const program = anchor.workspace.NotesDapp;

// seed usada en el programa
const NOTE_SEED = "note";

// datos de la nota
const title = "nota-" + Date.now();
const content = "Hola Solana desde Anchor";

// derivar la PDA exactamente igual que en el programa
const [notePDA] = anchor.web3.PublicKey.findProgramAddressSync(
  [
    Buffer.from(NOTE_SEED),
    provider.wallet.publicKey.toBuffer(),
    Buffer.from(title)
  ],
  program.programId
);

console.log("Note PDA:", notePDA.toString());

/* ------------------------------------------------ */
/* CREATE NOTE */
/* ------------------------------------------------ */

console.log("Creating note...");

const createTx = await program.methods
  .createNote(title, content)
  .accounts({
    note: notePDA,
    owner: provider.wallet.publicKey,
    systemProgram: anchor.web3.SystemProgram.programId
  })
  .rpc();

console.log("Create TX:", createTx);

/* ------------------------------------------------ */
/* READ NOTE */
/* ------------------------------------------------ */

const account = await program.account.noteAccount.fetch(notePDA);

console.log("Nota creada:", account);

/* ------------------------------------------------ */
/* UPDATE NOTE */
/* ------------------------------------------------ */

const newContent = "Contenido actualizado";

const updateTx = await program.methods
  .updateNote(title, newContent)
  .accounts({
    note: notePDA,
    owner: provider.wallet.publicKey
  })
  .rpc();

console.log("Update TX:", updateTx);

/* ------------------------------------------------ */
/* READ UPDATED NOTE */
/* ------------------------------------------------ */

const updated = await program.account.noteAccount.fetch(notePDA);

console.log("Nota actualizada:", updated);

/* ------------------------------------------------ */
/* DELETE NOTE (opcional para pruebas) */
/* ------------------------------------------------ */

// Descomentar solo si quieres probar el delete

/*
const deleteTx = await program.methods
  .deleteNote()
  .accounts({
    note: notePDA,
    owner: provider.wallet.publicKey
  })
  .rpc();

console.log("Delete TX:", deleteTx);

// intentar leer la cuenta (debe fallar)

try {
  await program.account.noteAccount.fetch(notePDA);
} catch (error) {
  console.log("La cuenta fue eliminada correctamente");
}
*/