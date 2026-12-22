import { PdfFiles } from "./pdfFiles";

export async function openPdf(content: ArrayBuffer) {
  const [pdfjs, { default: workerSrc }] = await Promise.all([
    import("pdfjs-dist/legacy/build/pdf.mjs"),
    import("pdfjs-dist/legacy/build/pdf.worker.min.mjs?url"),
  ]);
  pdfjs.GlobalWorkerOptions.workerSrc = workerSrc;
  const worker = new pdfjs.PDFWorker();
  await worker.promise;
  try {
    const pdf = await pdfjs.getDocument({
      data: content,
      worker,
      BinaryDataFactory: PdfFiles,
    }).promise;
    return {
      pdf,
      close: () => {
        worker.destroy();
      },
    };
  } catch (error) {
    worker.destroy();
    throw error;
  }
}
